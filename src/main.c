#include "cfg_rs.h"
#include "view_rs.h"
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

    View *v = view_new("Hello");
    printf("Initial title: %s\n", view_get_title(v));

    view_set_title(v, "World");
    printf("Updated title: %s\n", view_get_title(v));

    view_free(v);
    return 0;
}
