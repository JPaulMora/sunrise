# A world view can take its own projection

`WorldView::with_projection` draws that view with a column-major reversed-Z matrix instead of the symmetric field of view. A finite matrix is taken whatever `fov_degrees` is. A matrix that is not finite is refused as `WorldViewRefusalReason::Projection`. Existing views are unchanged: nothing to migrate.
