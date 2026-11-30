# Rotation

The MandArt engine preserves the mathematical coordinate and rotation
conventions of the original Swift application.

- Rotation is expressed in degrees, positive counter-clockwise.
- At zero rotation, the Mandelbrot needle points left.
- The original Swift implementation uses `3.14159` for pi.
- Rust uses top-down row-major storage, while Swift calculates
  from a bottom-left origin.

## Requirements

- Preserve the mathematical geometry of existing MandArt picture definitions.
- Mathematical site selection MUST use the engine's coordinate transformation.

## References

- [Original Swift implementation](https://github.com/BruceRanger/MandArt/blob/main/Sources/MandArt/Utilities/ArtImage.swift)
- [Original Swift gesture calculations](https://github.com/BruceRanger/MandArt/blob/main/Sources/MandArt/Views/ContentView%2BGestureCalculations.swift)
- [Rust implementation](mandart-core/src/get_grid_from_shape_inputs.rs)
- [Grid representation contract](ARCH.md)
- [Reference artwork: Bhj1.png](https://github.com/denisecase/MandArt-Discoveries/blob/main/brucehjohnson/Bhj1.png)
