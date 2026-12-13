#ifndef AEMU_INITPLAN_H
#define AEMU_INITPLAN_H

#ifdef __cplusplus
extern "C" {
#endif

/* One step of the guest boot plan. The strings point at static storage owned by this module. */
typedef struct AemuStep {
    const char* name;
    const char* alts;
    const char* wait_socket;
    int delay_ms;
    int restart;
} AemuStep;

/*
 * Fills out[0..cap) with the known guest services in boot order for an Android release.
 * Returns the number of steps the plan needs, which may be larger than cap; call again with a
 * bigger cap if that happens. zygote64 is ro.zygote == "zygote64"; has_app_process32 is whether
 * system/bin/app_process32 exists in the image.
 */
int aemu_init_plan(int api, int zygote64, int has_app_process32, AemuStep* out, int cap);

#ifdef __cplusplus
}
#endif

#endif
