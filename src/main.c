#include "cfg.h"
#include <stdio.h>

int main(void)
{
    printf("Initial cfg: foo=[%s] bar=[%s] x=%d y=%d\n", cfg_get_foo(),
           cfg_get_bar(), cfg_get_x(), cfg_get_y());

    cfg_set_foo("hello");
    cfg_set_bar("world");
    cfg_set_x(42);
    cfg_set_y(57);

    printf("Updated cfg: foo=[%s] bar=[%s] x=%d y=%d\n", cfg_get_foo(),
           cfg_get_bar(), cfg_get_x(), cfg_get_y());

    return 0;
}
