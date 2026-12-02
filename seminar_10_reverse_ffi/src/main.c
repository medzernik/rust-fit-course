#include "rust_add.h"
#include <stdio.h>

int main() {
    int res = rust_add(4, 6);

    printf("%d\n", res);

    return 0;
}

// 1. cargo build
// 2. gcc main.c <path_to_librustadd.a> -o main
// 3. ./main
