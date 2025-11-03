#include "view_impl.h"
#include <stdio.h>

void view_impl_set_title(struct view_impl *impl, const char *title)
{
    printf("title of impl [%s] changed to [%s]\n", impl->impl_id, title);
}
