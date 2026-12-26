#import <AppKit/AppKit.h>
#import <Sparkle/Sparkle.h>
#include <stdbool.h>

@interface HomefolioUpdates : NSObject <SPUUpdaterDelegate>
@property(nonatomic, strong) SPUStandardUpdaterController *controller;
@property(nonatomic) bool (*canRestart)(void);
@end

@implementation HomefolioUpdates
- (void)settings:(id)sender {
    SPUUpdater *updater = self.controller.updater;
    NSAlert *alert = [NSAlert new];
    alert.messageText = @"Software Updates";
    alert.informativeText = @"Homefolio can check daily for new versions. You always choose whether to download and install an update.";
    NSButton *checks = [NSButton checkboxWithTitle:@"Automatically check for updates" target:nil action:nil];
    checks.state = updater.automaticallyChecksForUpdates ? NSControlStateValueOn : NSControlStateValueOff;
    [checks sizeToFit];
    alert.accessoryView = checks;
    [alert addButtonWithTitle:@"Save"];
    [alert addButtonWithTitle:@"Cancel"];
    if ([alert runModal] == NSAlertFirstButtonReturn) {
        updater.automaticallyChecksForUpdates = checks.state == NSControlStateValueOn;
    }
}

- (BOOL)updaterShouldRelaunchApplication:(SPUUpdater *)updater {
    if (self.canRestart()) return YES;
    dispatch_async(dispatch_get_main_queue(), ^{
        NSAlert *alert = [NSAlert new];
        alert.messageText = @"Update postponed";
        alert.informativeText = @"Finish editing, stop sharing and wait for device operations in every window. Save any changed layout as a profile before clearing the draft. Then choose Check for Updates again.";
        [alert runModal];
    });
    return NO;
}
@end

void homefolio_start_updates(bool (*canRestart)(void)) {
    // Sparkle and the menu hold weak references to their delegates and targets.
    static HomefolioUpdates *updates;
    updates = [HomefolioUpdates new];
    updates.canRestart = canRestart;
    updates.controller = [[SPUStandardUpdaterController alloc] initWithUpdaterDelegate:updates userDriverDelegate:nil];
    NSMenu *menu = NSApp.mainMenu.itemArray.firstObject.submenu;
    [menu insertItemWithTitle:@"Check for Updates…" action:@selector(checkForUpdates:) keyEquivalent:@"" atIndex:0].target = updates.controller;
    [menu insertItemWithTitle:@"Update Settings…" action:@selector(settings:) keyEquivalent:@"" atIndex:1].target = updates;
    [menu insertItem:NSMenuItem.separatorItem atIndex:2];
}
