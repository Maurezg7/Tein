use super::{OnlineTrack, Resolved, Source, path_segments};
use crate::net::{self, Result};
use serde_json::{Value, json};

pub fn is_link(s: &str) -> bool {
    s.starts_with("https://open.spotify.com/") || s.starts_with("spotify:")
}

fn parse(input: &str) -> Option<(String, String)> {
    if let Some(rest) = input.strip_prefix("spotify:") {
        let (kind, id) = rest.split_once(':')?;
        return Some((kind.to_string(), id.to_string()));
    }
    let segs: Vec<String> = path_segments(input)
        .into_iter()
        .filter(|s| !s.starts_with("intl-") && s != "embed")
        .collect();
    match segs.as_slice() {
        [kind, id, ..] => Some((kind.clone(), id.clone())),
        _ => None,
    }
}

/// Reads track metadata from Spotify's public embed page (no account needed).
pub fn resolve(input: &str) -> Result<Resolved> {
    let (kind, id) = parse(input).ok_or("Link de Spotify no reconocido")?;
    if !matches!(kind.as_str(), "track" | "album" | "playlist") {
        return Err("Solo se aceptan links de canciones, álbumes o playlists de Spotify".into());
    }
    let html = net::get_text(
        &format!("https://open.spotify.com/embed/{kind}/{id}"),
        net::BROWSER_UA,
    )?;
    let start_tag = "<script id=\"__NEXT_DATA__\" type=\"application/json\">";
    let start = html
        .find(start_tag)
        .ok_or("Spotify cambió su página, no se pudo leer")?
        + start_tag.len();
    let end = html[start..]
        .find("</script>")
        .ok_or("Respuesta de Spotify incompleta")?
        + start;
    let data: Value = serde_json::from_str(&html[start..end]).map_err(|e| e.to_string())?;
    let entity = &data["props"]["pageProps"]["state"]["data"]["entity"];
    let name = entity["name"]
        .as_str()
        .or(entity["title"].as_str())
        .unwrap_or("Spotify")
        .to_string();

    let mut tracks: Vec<OnlineTrack> = if kind == "track" {
        let artists: Vec<&str> = entity["artists"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a["name"].as_str())
            .collect();
        vec![track(&name, &artists.join(", "), &entity["duration"])]
    } else {
        entity["trackList"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| {
                let artist = t["subtitle"].as_str().unwrap_or("").replace('\u{a0}', " ");
                track(t["title"].as_str().unwrap_or(""), &artist, &t["duration"])
            })
            .filter(|t| !t.title.is_empty())
            .collect()
    };
    if kind == "playlist" && tracks.len() >= EMBED_LIMIT {
        let token = data["props"]["pageProps"]["state"]["settings"]["session"]["accessToken"]
            .as_str()
            .unwrap_or("");
        if let Err(e) = more_playlist_tracks(&id, token, &mut tracks) {
            log::warn!("spotify playlist paging: {e}");
        }
    }
    if tracks.is_empty() {
        return Err("No se encontraron canciones en ese link".into());
    }
    Ok(Resolved {
        label: format!("Spotify: {name}"),
        tracks,
        collection: (kind != "track").then_some(name),
    })
}

const EMBED_LIMIT: usize = 100;
const MAX_TRACKS: usize = 5000;
const FETCH_PLAYLIST_HASH: &str =
    "19ff1327c29e99c208c86d7a9d8f1929cfdf3d3202a0ff4253c821f1901aa94d";

/// The embed page lists only the first 100 tracks; the rest come from the web player API.
fn more_playlist_tracks(id: &str, token: &str, tracks: &mut Vec<OnlineTrack>) -> Result<()> {
    if token.is_empty() {
        return Err("sin token".into());
    }
    let auth = format!("Bearer {token}");
    let ext = json!({ "persistedQuery": { "version": 1, "sha256Hash": FETCH_PLAYLIST_HASH } });
    let mut offset = tracks.len();
    let mut fetched = Vec::new();
    while offset < MAX_TRACKS {
        let vars =
            json!({ "uri": format!("spotify:playlist:{id}"), "offset": offset, "limit": 100 });
        let url = format!(
            "https://api-partner.spotify.com/pathfinder/v1/query?operationName=fetchPlaylist&variables={}&extensions={}",
            net::url_encode(&vars.to_string()),
            net::url_encode(&ext.to_string())
        );
        let text = net::get_text_with(
            &url,
            &[("User-Agent", net::BROWSER_UA), ("Authorization", &auth)],
        )?;
        let resp: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let content = &resp["data"]["playlistV2"]["content"];
        let items = content["items"]
            .as_array()
            .ok_or("respuesta sin canciones")?;
        if items.is_empty() {
            break;
        }
        offset += items.len();
        for item in items {
            let t = &item["itemV2"]["data"];
            let artists: Vec<&str> = t["artists"]["items"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a["profile"]["name"].as_str())
                .collect();
            let name = t["name"].as_str().unwrap_or("");
            if !name.is_empty() {
                fetched.push(track(
                    name,
                    &artists.join(", "),
                    &t["trackDuration"]["totalMilliseconds"],
                ));
            }
        }
        if offset >= content["totalCount"].as_u64().unwrap_or(0) as usize {
            break;
        }
    }
    tracks.extend(fetched);
    Ok(())
}

fn track(title: &str, artist: &str, duration_ms: &Value) -> OnlineTrack {
    OnlineTrack {
        title: title.to_string(),
        artist: artist.to_string(),
        duration_secs: (duration_ms.as_u64().unwrap_or(0) / 1000) as u32,
        source: Source::Match,
        origin: "Spotify",
    }
}

const SEARCH_OP: &str = "searchSuggestions";
const SEARCH_HASH: &str = "384b40abf8539c17d0627bc004f87b92b98bead65ff7173f68895633c66b1c06";
/// Any public track: its embed page hands out the anonymous web-player token.
const TOKEN_PAGE: &str = "https://open.spotify.com/embed/track/4cOdK2wGLETKBW3PvgPWqT";

/// Looks a song up by name in Spotify's public web-player catalogue (no account needed).
pub fn search(query: &str) -> Result<Vec<OnlineTrack>> {
    let html = net::get_text(TOKEN_PAGE, net::BROWSER_UA)?;
    let token = html
        .split_once("\"accessToken\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(token, _)| token)
        .ok_or("Spotify cambió su página, no se pudo buscar")?;
    let data = match search_with(query, token, SEARCH_HASH) {
        Ok(data) if data["data"]["searchV2"].is_object() => data,
        // Spotify rotates the query id with each web-player build.
        _ => search_with(query, token, &current_search_hash()?)?,
    };
    let tracks = search_tracks(&data);
    if tracks.is_empty() {
        return Err("Spotify no encontró canciones con ese nombre".into());
    }
    Ok(tracks)
}

fn search_tracks(data: &Value) -> Vec<OnlineTrack> {
    data["data"]["searchV2"]["topResultsV2"]["itemsV2"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| &item["item"]["data"])
        .filter(|t| t["__typename"] == "Track")
        .filter_map(|t| {
            let artists: Vec<&str> = t["artists"]["items"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a["profile"]["name"].as_str())
                .collect();
            let cover = t["albumOfTrack"]["coverArt"]["sources"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| c["height"].as_u64().is_some_and(|h| h >= 200))
                .min_by_key(|c| c["height"].as_u64())
                .and_then(|c| c["url"].as_str())
                .filter(|u| u.starts_with("https://"));
            Some(OnlineTrack {
                title: t["name"].as_str().filter(|n| !n.is_empty())?.to_string(),
                artist: artists.join(", "),
                duration_secs: (t["duration"]["totalMilliseconds"].as_u64().unwrap_or(0) / 1000)
                    as u32,
                source: cover.map_or(Source::Match, |u| Source::Catalog(u.to_string())),
                origin: "Spotify",
            })
        })
        .collect()
}

fn search_with(query: &str, token: &str, hash: &str) -> Result<Value> {
    let vars = json!({
        "query": query,
        "limit": 30,
        "numberOfTopResults": 30,
        "offset": 0,
        "includeAuthors": false
    });
    let ext = json!({ "persistedQuery": { "version": 1, "sha256Hash": hash } });
    let url = format!(
        "https://api-partner.spotify.com/pathfinder/v1/query?operationName={SEARCH_OP}&variables={}&extensions={}",
        net::url_encode(&vars.to_string()),
        net::url_encode(&ext.to_string())
    );
    let auth = format!("Bearer {token}");
    let text = net::get_text_with(
        &url,
        &[("User-Agent", net::BROWSER_UA), ("Authorization", &auth)],
    )?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// The desktop page is the one that ships the search query id.
const DESKTOP_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0 Safari/537.36";

/// Reads the current query id from the web player's script.
pub(super) fn current_search_hash() -> Result<String> {
    let failed = "Spotify cambió su buscador; pegá el enlace de la canción";
    let page = net::get_text("https://open.spotify.com/search", DESKTOP_UA)?;
    let prefix = "src=\"https://open.spotifycdn.com/cdn/build/web-player/web-player.";
    let start = page.find(prefix).ok_or(failed)? + 5;
    let end = page[start..].find('"').ok_or(failed)? + start;
    let script = net::get_text(&page[start..end], DESKTOP_UA)?;
    let marker = format!("\"{SEARCH_OP}\",\"query\",\"");
    let at = script.find(&marker).ok_or(failed)? + marker.len();
    let hash = script.get(at..at + 64).ok_or(failed)?;
    if !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(failed.into());
    }
    Ok(hash.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_results_become_catalog_tracks() {
        let data = json!({"data": {"searchV2": {"topResultsV2": {"itemsV2": [
            {"item": {"__typename": "TrackResponseWrapper", "data": {
                "__typename": "Track",
                "name": "De Música Ligera",
                "duration": {"totalMilliseconds": 212893},
                "artists": {"items": [
                    {"profile": {"name": "Soda Stereo"}},
                    {"profile": {"name": "Otro"}}
                ]},
                "albumOfTrack": {"coverArt": {"sources": [
                    {"url": "https://i.scdn.co/image/small", "height": 64},
                    {"url": "https://i.scdn.co/image/mid", "height": 300},
                    {"url": "https://i.scdn.co/image/big", "height": 640}
                ]}}
            }}},
            {"item": {"data": {"__typename": "Artist", "profile": {"name": "Soda Stereo"}}}},
            {"item": {"data": {"__typename": "Track", "name": "Sin portada"}}},
            {"item": {"data": {"__typename": "Track", "name": ""}}},
            {"item": {"data": {"__typename": "Track", "name": "Portada insegura",
                "albumOfTrack": {"coverArt": {"sources": [
                    {"url": "http://example.com/a.jpg", "height": 300}
                ]}}}}}
        ]}}}});
        let tracks = search_tracks(&data);
        assert_eq!(tracks.len(), 3);
        assert_eq!(tracks[0].title, "De Música Ligera");
        assert_eq!(tracks[0].artist, "Soda Stereo, Otro");
        assert_eq!(tracks[0].duration_secs, 212);
        assert_eq!(tracks[0].origin, "Spotify");
        assert!(
            matches!(&tracks[0].source, Source::Catalog(u) if u == "https://i.scdn.co/image/mid")
        );
        assert!(matches!(tracks[1].source, Source::Match));
        assert_eq!(tracks[1].duration_secs, 0);
        assert!(matches!(tracks[2].source, Source::Match));
    }

    #[test]
    fn empty_or_unexpected_search_response_has_no_tracks() {
        assert!(search_tracks(&json!({})).is_empty());
        assert!(
            search_tracks(&json!({"errors": [{"message": "PersistedQueryNotFound"}]})).is_empty()
        );
        assert!(
            search_tracks(&json!({"data": {"searchV2": {"topResultsV2": {"itemsV2": "x"}}}}))
                .is_empty()
        );
    }
}
