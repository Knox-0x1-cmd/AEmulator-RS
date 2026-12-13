#include "initplan.h"

#include <cstring>

namespace {

struct Rule {
    const char* name;
    const char* alts;
    const char* wait_socket;
    int delay_ms;
    int restart;
    int min_api;
};

/*
 * Kotlin used to own this table. The order is the one init itself uses, and every entry keeps the
 * release gate and the pause the host applies before starting the next one. A device-specific
 * change belongs in the entry of the release it was tested on, never in the loop below.
 */
const Rule kOrder[] = {
    {"servicemanager", "", "", 1500, 0, 0},
    {"hwservicemanager", "", "", 800, 0, 26},
    {"vndservicemanager", "", "", 500, 0, 26},
    {"surfaceflinger", "", "", 2000, 0, 14},
    {"healthd", "", "", 500, 0, 19},
    {"keystore", "", "", 300, 0, 0},
    {"installd", "", "installd", 0, 0, 0},
    {"netd", "", "netd", 0, 0, 0},
    {"drm", "drmserver", "", 500, 0, 0},
    {"media", "mediaserver", "", 1000, 1, 0},
    {"zygote", "", "", 0, 0, 0},
    {"zygote_secondary", "", "", 0, 0, 21},
};

const int kRuleCount = static_cast<int>(sizeof(kOrder) / sizeof(kOrder[0]));

}  // namespace

extern "C" int aemu_init_plan(int api, int zygote64, int has_app_process32, AemuStep* out, int cap) {
    int n = 0;
    for (int i = 0; i < kRuleCount; i++) {
        const Rule& r = kOrder[i];
        if (api >= 1 && api < r.min_api) continue;
        if (std::strcmp(r.name, "zygote_secondary") == 0 &&
            (zygote64 != 0 || has_app_process32 == 0)) {
            continue;
        }

        const char* wait = r.wait_socket;
        int delay = r.delay_ms;
        /* 8.0+ installd and 10+ netd are binder services: there is no socket on disk to wait for. */
        if (std::strcmp(r.name, "installd") == 0 && api >= 26) {
            wait = "";
            delay = 300;
        }
        if (std::strcmp(r.name, "netd") == 0 && api >= 29) {
            wait = "";
            delay = 500;
        }

        if (out != 0 && n < cap) {
            out[n].name = r.name;
            out[n].alts = r.alts;
            out[n].wait_socket = wait;
            out[n].delay_ms = delay;
            out[n].restart = r.restart;
        }
        n++;
    }
    return n;
}
