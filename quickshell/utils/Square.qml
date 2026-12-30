pragma Singleton
import QtQuick

QtObject {
    // The largest square of a picture of `ratio` (width / height), `zoom` times smaller, in parts
    // of its width and of its height.
    function part(ratio: real, zoom: real): size {
        if (!(ratio > 0) || !(zoom > 0))
            return Qt.size(1, 1);
        return Qt.size(Math.min(1, 1 / ratio) / zoom, Math.min(1, ratio) / zoom);
    }

    // The closest centre that leaves the square inside the picture.
    function inside(centre: point, part: size): point {
        const clamp = (value, half) => Math.min(1 - half, Math.max(half, value));
        return Qt.point(clamp(centre.x, part.width / 2), clamp(centre.y, part.height / 2));
    }
}
