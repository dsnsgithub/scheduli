#ifndef SCHEDULI_BRIDGING_HEADER_H
#define SCHEDULI_BRIDGING_HEADER_H

#import <UIKit/UIKit.h>
#include <stdbool.h>

void gpui_ios_register_app(void);
void *gpui_ios_initialize(void);
void gpui_ios_did_finish_launching(void *app_ptr);
void gpui_ios_will_enter_foreground(void *app_ptr);
void gpui_ios_did_become_active(void *app_ptr);
void gpui_ios_will_resign_active(void *app_ptr);
void gpui_ios_did_enter_background(void *app_ptr);

#endif /* SCHEDULI_BRIDGING_HEADER_H */
