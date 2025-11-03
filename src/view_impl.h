#ifndef VIEW_IMPL_H
#define VIEW_IMPL_H

struct view_impl {
    const char *impl_id;
};

// XXX: needed for view_rs.h
typedef struct view_impl view_impl;

void view_impl_set_title(struct view_impl *impl, const char *title);

#endif // VIEW_IMPL_H
