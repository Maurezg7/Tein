#import <AVFoundation/AVFoundation.h>
#import <MediaPlayer/MediaPlayer.h>
#import <UIKit/UIKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <stdbool.h>
#include <math.h>

extern void tein_command(int64_t action);
extern void tein_selected(int kind, const char *path);

@interface TeinPicker : NSObject <UIDocumentPickerDelegate, UIAdaptivePresentationControllerDelegate>
@property(nonatomic) int kind; // 0 = folder, 1 = image, 2 = file (.wsz / .m3u)
@end
static TeinPicker *pickerDelegate;

@implementation TeinPicker
- (void)finish:(NSURL *)url {
    if (pickerDelegate != self) return;
    tein_selected(self.kind, url.fileSystemRepresentation);
    pickerDelegate = nil;
}
- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)controller { [self finish:nil]; }
- (void)presentationControllerDidDismiss:(UIPresentationController *)controller { [self finish:nil]; }
- (void)documentPicker:(UIDocumentPickerViewController *)controller didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    NSURL *url = urls.firstObject;
    if (self.kind == 0 || !url) { [self finish:url]; return; }
    if (self.kind == 2) {
        // Keep the original path when the file already lives inside the app's Documents directory
        // so relative .m3u entries resolve against the real library folder without making a temp copy.
        NSURL *docs = [[NSFileManager defaultManager] URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask].firstObject;
        NSString *docsPath = docs.URLByStandardizingPath.URLByResolvingSymlinksInPath.path;
        NSString *filePath = url.URLByStandardizingPath.URLByResolvingSymlinksInPath.path;
        if (docsPath.length && filePath.length &&
            ([filePath isEqualToString:docsPath] || [filePath hasPrefix:[docsPath stringByAppendingString:@"/"]])) {
            NSNumber *regular = nil, *size = nil;
            BOOL ok = [url getResourceValue:&regular forKey:NSURLIsRegularFileKey error:nil] && regular.boolValue &&
                      [url getResourceValue:&size forKey:NSURLFileSizeKey error:nil] && size.unsignedLongLongValue <= 32ULL * 1024 * 1024;
            [self finish:ok ? url : nil];
            return;
        }
    }
    // Copy images and external imported files (.wsz/.m3u) into a private temporary location while scoped access is active.
    int kind = self.kind;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        BOOL scoped = [url startAccessingSecurityScopedResource];
        __block NSURL *copy = nil;
        NSFileCoordinator *coordinator = [[NSFileCoordinator alloc] initWithFilePresenter:nil];
        [coordinator coordinateReadingItemAtURL:url options:0 error:nil byAccessor:^(NSURL *source) {
            NSNumber *regular, *size;
            if (![source getResourceValue:&regular forKey:NSURLIsRegularFileKey error:nil] || !regular.boolValue ||
                ![source getResourceValue:&size forKey:NSURLFileSizeKey error:nil] || size.unsignedLongLongValue > 32ULL * 1024 * 1024) return;
            NSFileManager *fm = [NSFileManager defaultManager];
            NSURL *dst;
            if (kind == 2) {
                NSURL *root = [[NSURL fileURLWithPath:NSTemporaryDirectory()] URLByAppendingPathComponent:@"tein-import" isDirectory:YES];
                NSURL *dir = [root URLByAppendingPathComponent:NSUUID.UUID.UUIDString isDirectory:YES];
                [fm createDirectoryAtURL:dir withIntermediateDirectories:YES attributes:nil error:nil];
                NSString *name = source.lastPathComponent.length ? source.lastPathComponent : @"picked-file";
                dst = [dir URLByAppendingPathComponent:name];
            } else {
                dst = [[NSURL fileURLWithPath:NSTemporaryDirectory()] URLByAppendingPathComponent:NSUUID.UUID.UUIDString];
            }
            if ([fm copyItemAtURL:source toURL:dst error:nil]) copy = dst;
        }];
        if (scoped) [url stopAccessingSecurityScopedResource];
        dispatch_async(dispatch_get_main_queue(), ^{ [self finish:copy]; });
    });
}
@end

bool tein_ios_pick(int kind) {
    if (!NSThread.isMainThread || pickerDelegate) return false;
    UIViewController *root = nil;
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (![scene isKindOfClass:UIWindowScene.class] || scene.activationState != UISceneActivationStateForegroundActive) continue;
        for (UIWindow *window in ((UIWindowScene *)scene).windows)
            if (window.isKeyWindow) root = window.rootViewController;
    }
    if (!root || root.presentedViewController) return false;
    NSArray<UTType *> *types = kind == 1 ? @[UTTypeImage] : (kind == 2 ? @[UTTypeItem] : @[UTTypeFolder]);
    UIDocumentPickerViewController *picker = [[UIDocumentPickerViewController alloc]
        initForOpeningContentTypes:types asCopy:NO];
    if (kind == 0) picker.directoryURL = [[NSFileManager defaultManager] URLsForDirectory:NSDocumentDirectory inDomains:NSUserDomainMask].firstObject;
    pickerDelegate = [TeinPicker new];
    pickerDelegate.kind = kind;
    picker.delegate = pickerDelegate;
    picker.presentationController.delegate = pickerDelegate;
    [root presentViewController:picker animated:YES completion:nil];
    return true;
}

static void bindCommand(MPRemoteCommand *command, int64_t action) {
    [command addTargetWithHandler:^MPRemoteCommandHandlerStatus(MPRemoteCommandEvent *event) {
        tein_command(action);
        return MPRemoteCommandHandlerStatusSuccess;
    }];
}
void tein_ios_init(void) {
    [AVAudioSession.sharedInstance setCategory:AVAudioSessionCategoryPlayback error:nil];
    [NSNotificationCenter.defaultCenter addObserverForName:AVAudioSessionRouteChangeNotification object:AVAudioSession.sharedInstance queue:nil usingBlock:^(NSNotification *note) {
        if ([note.userInfo[AVAudioSessionRouteChangeReasonKey] unsignedIntegerValue] == AVAudioSessionRouteChangeReasonOldDeviceUnavailable) {
            tein_command(6); // Park before switching to the speaker.
        }
    }];
    [NSNotificationCenter.defaultCenter addObserverForName:AVAudioSessionInterruptionNotification object:AVAudioSession.sharedInstance queue:nil usingBlock:^(NSNotification *note) {
        NSDictionary *info = note.userInfo;
        if ([info[AVAudioSessionInterruptionTypeKey] unsignedIntegerValue] == AVAudioSessionInterruptionTypeBegan) {
            tein_command(7);
        } else {
            BOOL resume = ([info[AVAudioSessionInterruptionOptionKey] unsignedIntegerValue] & AVAudioSessionInterruptionOptionShouldResume) != 0;
            tein_command(resume ? 9 : 8);
        }
    }];
    [NSNotificationCenter.defaultCenter addObserverForName:UIApplicationDidBecomeActiveNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
        tein_command(10); // Rescan files copied while Tein was in the background.
        static dispatch_once_t once;
        dispatch_once(&once, ^{
            MPRemoteCommandCenter *c = MPRemoteCommandCenter.sharedCommandCenter;
            bindCommand(c.togglePlayPauseCommand, 1); bindCommand(c.nextTrackCommand, 2); bindCommand(c.previousTrackCommand, 3);
            bindCommand(c.pauseCommand, 4); bindCommand(c.playCommand, 5);
            [c.changePlaybackPositionCommand addTargetWithHandler:^MPRemoteCommandHandlerStatus(MPRemoteCommandEvent *event) {
                NSTimeInterval t = ((MPChangePlaybackPositionCommandEvent *)event).positionTime;
                if (!isfinite(t) || t < 0 || t > UINT32_MAX) return MPRemoteCommandHandlerStatusCommandFailed;
                tein_command(-(int64_t)(t * 1000) - 1);
                return MPRemoteCommandHandlerStatusSuccess;
            }];
        });
    }];
}
void tein_ios_media(const char *rawTitle, const char *rawArtist, bool playing, int64_t pos, int64_t dur) {
    NSString *title = [NSString stringWithUTF8String:rawTitle], *artist = [NSString stringWithUTF8String:rawArtist];
    dispatch_async(dispatch_get_main_queue(), ^{
        MPNowPlayingInfoCenter.defaultCenter.nowPlayingInfo = title.length ? @{
            MPMediaItemPropertyTitle: title, MPMediaItemPropertyArtist: artist,
            MPMediaItemPropertyPlaybackDuration: @(dur / 1000.0),
            MPNowPlayingInfoPropertyElapsedPlaybackTime: @(pos / 1000.0),
            MPNowPlayingInfoPropertyPlaybackRate: @(playing ? 1.0 : 0.0)
        } : nil;
    });
}
