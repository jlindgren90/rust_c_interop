#include "cfg_rs.h"
#include "view_rs.h"
#include <stdio.h>

int main(void)
{
    printf("Initial cfg: foo=[%s] bar=[%s] x=%d y=%d\n", cfg_get_str(CfgFoo),
           cfg_get_str(CfgBar), cfg_get_int(CfgX), cfg_get_int(CfgY));

    cfg_set_str(CfgFoo, "hello");
    cfg_set_str(CfgBar, "world");
    cfg_set_int(CfgX, 42);
    cfg_set_int(CfgY, 57);

    printf("Updated cfg: foo=[%s] bar=[%s] x=%d y=%d\n", cfg_get_str(CfgFoo),
           cfg_get_str(CfgBar), cfg_get_int(CfgX), cfg_get_int(CfgY));

    ViewId v = view_new("Hello");
    printf("Initial title: %s\n", view_get_title(v));

    view_set_title(v, "World");
    printf("Updated title: %s\n", view_get_title(v));

    view_free(v);
    printf("Title after free: %s\n", view_get_title(v));

    return 0;
}
