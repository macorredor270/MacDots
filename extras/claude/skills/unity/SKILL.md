---
name: unity
description: Unity 6 HDRP project: terrain, meshes, shaders, C# scripts, performance, or recompilation.
---
# Unity 6 HDRP

- Use the project path the user gives. Do not write it into the skill.
- Open the editor with `-force-vulkan` if the machine needs it.
- Read only the section of the project documentation that you need.

## Rules
- Do not scan `Library/ Logs/ Temp/ Obj/ .venv/`.
- After editing C#, read the compilation errors before continuing.
- Change Unity preferences only with the editor closed.

## Common traps
1. PNGs generated from Python can be upside down: check the vertical axis.
2. Several layers in one RGBA are corrupted when resized: use one grayscale PNG per layer.
3. Mesh `.asset` references break if they are created and referenced in the same step.
4. The terrain ignores the FBX rotation and scale: use the terrain prefab.
5. Terrain trees may not appear with `cam.Render()` in edit mode: capture in Play mode.
6. If it does not recompile: `ImportAsset(ForceUpdate)` + `RequestScriptCompilation`.
7. `pgrep -x Unity` may return several PIDs: close the one with `-projectPath`.
8. `Cursor` is ambiguous with UIElements: use `UnityEngine.Cursor`.
9. The HDRP sun must be white; use color temperature.

## Performance
Measure before optimizing. Review LOD, GPU Resident Drawer, shadows, render
resolution, and shader cost. Record the resolution and hardware used for the test.
