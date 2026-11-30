# OpenXR field-of-view tangents build a world-view projection

`openxr_projection(left, right, down, up, far)` turns the tangents of OpenXR's `angleLeft`, `angleRight`, `angleDown`, and `angleUp` into the reversed-Z matrix [`WorldView::with_projection`](../sunrise-mod-render/src/render.rs) takes. A mod that is not OpenXR passes any matrix and does not call this function. Nothing to migrate.
