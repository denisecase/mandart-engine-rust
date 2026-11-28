<#
============================================================
shape.config.psd1 (PROJECT-SPECIFIC) - Project Shape
============================================================
Updated: 2026-11-28

WHAT: Project-specific configuration for shape.ps1.

WHY: Keep the standard ALL-REPOS script unchanged while
     accommodating project-specific directory structures.

OBS: Extends the standard configuration.
OBS: Does not affect Git tracking or modify project files.
OBS: PowerShell data files support comments and annotations.

CUSTOM: Adjust entries to reflect project structure.
============================================================
#>

@{
    # WHY: Exclude additional project-specific directories.
    # NOTE: Entries are directory names matched at any depth.

    ExcludedDirectories = @()

    # WHY: Retain directories in the project shape without
    #      listing every input, reference, or generated file.
    # NOTE: Entries are paths relative to the project root.
    # NOTE: Use forward slashes.

    CollapsedDirectories = @(
        "input",        # Original MandArt definitions and images
        "input_small",  # Reduced input collection
        "input_swift",  # Swift reference calculations
        "output",       # Generated calculation results
        "public/pkg"    # WASM deployment artifacts
    )
}
