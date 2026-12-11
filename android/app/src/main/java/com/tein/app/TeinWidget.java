package com.tein.app;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.widget.RemoteViews;

/** Home-screen playback widget connected to TeinBridge / PlaybackService. */
public class TeinWidget extends AppWidgetProvider {
    static final String ACTION_PREV = "com.tein.app.WIDGET_PREV";
    static final String ACTION_TOGGLE = "com.tein.app.WIDGET_TOGGLE";
    static final String ACTION_NEXT = "com.tein.app.WIDGET_NEXT";

    @Override
    public void onUpdate(Context context, AppWidgetManager mgr, int[] ids) {
        for (int id : ids) {
            mgr.updateAppWidget(id, buildViews(context));
        }
    }

    @Override
    public void onReceive(Context context, Intent intent) {
        super.onReceive(context, intent);
        String action = intent != null ? intent.getAction() : null;
        if (ACTION_PREV.equals(action)) {
            dispatch(context, TeinBridge.ACTION_PREV);
        } else if (ACTION_TOGGLE.equals(action)) {
            dispatch(context, TeinBridge.ACTION_TOGGLE);
        } else if (ACTION_NEXT.equals(action)) {
            dispatch(context, TeinBridge.ACTION_NEXT);
        }
    }

    private static void dispatch(Context context, int bridgeAction) {
        if (TeinBridge.title.isEmpty() && PlaybackService.instance == null) {
            Intent open = new Intent(context, MainActivity.class)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
            context.startActivity(open);
            return;
        }
        TeinBridge.push(bridgeAction);
        refreshAll(context);
    }

    static void refreshAll(Context context) {
        try {
            AppWidgetManager mgr = AppWidgetManager.getInstance(context);
            int[] ids = mgr.getAppWidgetIds(new ComponentName(context, TeinWidget.class));
            if (ids == null || ids.length == 0) return;
            RemoteViews views = buildViews(context);
            for (int id : ids) {
                mgr.updateAppWidget(id, views);
            }
        } catch (RuntimeException e) {
            android.util.Log.w("tein", "No se pudo actualizar el widget", e);
        }
    }

    private static RemoteViews buildViews(Context context) {
        RemoteViews v = new RemoteViews(context.getPackageName(), R.layout.widget_tein);
        String title = TeinBridge.title;
        String artist = TeinBridge.artist;
        boolean hasTrack = title != null && !title.isEmpty();
        v.setTextViewText(R.id.widget_title, hasTrack ? title : "Tein");
        v.setTextViewText(R.id.widget_artist, hasTrack ? artist : "Tocá para abrir tu música");
        v.setImageViewResource(R.id.widget_play, TeinBridge.playing ? R.drawable.ic_pause : R.drawable.ic_play);

        Intent open = new Intent(context, MainActivity.class)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_SINGLE_TOP);
        PendingIntent openPi = PendingIntent.getActivity(
                context, 0, open, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        v.setOnClickPendingIntent(R.id.widget_info, openPi);
        v.setOnClickPendingIntent(R.id.widget_icon, openPi);

        v.setOnClickPendingIntent(R.id.widget_prev, actionIntent(context, ACTION_PREV, 11));
        v.setOnClickPendingIntent(R.id.widget_play, actionIntent(context, ACTION_TOGGLE, 12));
        v.setOnClickPendingIntent(R.id.widget_next, actionIntent(context, ACTION_NEXT, 13));
        return v;
    }

    private static PendingIntent actionIntent(Context context, String action, int code) {
        Intent i = new Intent(context, TeinWidget.class).setAction(action);
        return PendingIntent.getBroadcast(
                context, code, i, PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }
}
