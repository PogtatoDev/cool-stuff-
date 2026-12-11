#include <SDL2/SDL_pixels.h>
#include <shittyfb.h>

uint32_t rgb(uint32_t r, uint32_t g, uint32_t b) {
    return (r << 16) | (g << 8) | b;
}

int main() {
    SDL_Init(SDL_INIT_VIDEO);
    sfb_window window = sfb_open_window(SDL_WINDOW_SHOWN, 0, 640, 480, -1);
    window.target_fps = 60;
    uint32_t* buffer = calloc(640 * 480, sizeof(uint32_t));

    SDL_Event e;
    while (window.is_open) {
        while (SDL_PollEvent(&e)) {
            if (e.type == SDL_QUIT) {
                window.is_open = false;
            }
        }

        for (int i = 0; i < (640 * 480); i++) {
            buffer[i] = 255;
        }

        sfb_update_with_buffer(&window, buffer, 640, 480);
    }

    sfb_close(&window);
    free(buffer);
    return 0;
}
