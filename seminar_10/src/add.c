#include "add.h"

Point add_points(Point *a, Point *b) {
  struct Point res = {
    .x =  a->x + b->x,
    .y =  b->y + a->y,
  };

  return res;
}
