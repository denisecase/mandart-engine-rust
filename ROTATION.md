# Rotation

## Purpose

Preserve the orientation of existing MandArt picture definitions
created with the original SwiftUI application.

## Reference Artwork

The `Bhj1.mandart` picture definition provides a historical
orientation reference.

- Expected orientation: needle pointing left.
- Original Rust implementation: needle pointing up.
- Corrected Rust implementation: needle pointing left.

## Rotation Convention

The picture definition stores `theta` in degrees.

The Rust engine converts this angle to radians and applies
an additional rotation for compatibility with the original
MandArt application.

The implemented transformation is:

```rust
let theta_r = std::f64::consts::PI * (-shape_inputs.theta) / 180.0;

let theta_rust =
    -theta_r + std::f64::consts::FRAC_PI_2 + std::f64::consts::PI;
```

Mathematically:

$$
\theta_{\mathrm{rust}}
= \frac{\pi\theta_{\mathrm{degrees}}}{180}
+ \frac{3\pi}{2}
$$

## Coordinate Transformation

Image coordinates are converted to centered, scaled offsets
and then rotated into the complex plane.

```rust
let x0 = x_center + d_x * theta_rust.cos() - d_y * theta_rust.sin();
let y0 = y_center + d_x * theta_rust.sin() + d_y * theta_rust.cos();
```

REQ: Apply the picture rotation consistently for all
Mandelbrot powers.

REQ: Preserve the orientation of existing MandArt artwork.

## Picture Rotation vs. Complex Exponentiation

Two distinct angles occur in the computational engine:

- **Picture rotation:** determines how image coordinates map
  into the complex plane.
- **Complex argument:** determines the angular component of
  a complex number during exponentiation.

Complex exponentiation uses direct algebraic formulas for
powers 2 and 3. Other integer powers use polar coordinates:

$$
(re^{i\phi})^p = r^p e^{ip\phi}
$$

The complex argument is calculated using `atan2`.
It is independent of the picture rotation parameter.

## Verification

- Verify that `Bhj1.mandart` retains its expected orientation.
- Verify that changing picture rotation changes the iteration grid.
- Verify rotation behavior for multiple Mandelbrot powers.
- Preserve row-major ordering as specified in [ARCH.md](ARCH.md).

## Implementation

See [get_grid_from_shape_inputs.rs](mandart-core/src/get_grid_from_shape_inputs.rs).
