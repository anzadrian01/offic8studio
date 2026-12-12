# Mixamo character pipeline

## Target output

The target is a full-body, unrigged humanoid mesh that can be submitted to Mixamo's Auto-Rigger. OFFIC8 Studio generates/imports the mesh and exports FBX through the locally installed Blender executable. Mixamo creates the skeleton and skin weights after upload.

## Reference image checklist

- One full-body character, front-facing, centered, with the entire head, hands, feet, and limbs visible.
- Neutral A-pose or T-pose; arms slightly separated from the torso and legs separated from each other.
- Both hands visible with fingers distinguishable; no hands hidden behind the body.
- Plain, uncluttered background and even lighting.
- Avoid props, weapons, bags, capes, long loose accessories, crossed limbs, and cropped joints.
- Prefer a single character rather than a group or a multi-view collage.

A single image cannot reveal the back or hidden surfaces. The generator estimates those areas, so inspect the rear and underside before exporting.

## OFFIC8 Studio workflow

1. Start Modly on the same Windows PC.
2. Open OFFIC8 Studio → Image to 3D.
3. Choose the full-body reference image and check the local Modly connection.
4. Enter an installed Modly model ID and generate. The Hunyuan3D 2 Mini extension ID is `hunyuan3d-mini`; choose another installed model ID when needed.
5. Inspect the generated GLB in the OFFIC8 Studio viewport. Look for missing/fused limbs, holes, floating fragments, severe asymmetry, and missing hands or feet.
6. Export as FBX using the configured Blender executable.
7. Upload the FBX to Mixamo Auto-Rigger and place the requested joint markers carefully.

## Important limitations

- Image-to-3D output is **not rigged**. It contains no Mixamo skeleton or skin weights unless a future pipeline explicitly adds them.
- FBX conversion is not rigging. Blender export only converts the current scene into FBX.
- A successful GLB/FBX export does not guarantee Mixamo will accept or correctly rig the mesh.
- Highly stylized anime proportions, oversized clothing, skirts, long hair, and accessories can confuse automatic joint detection.
- A clean T-pose/A-pose reference and manual mesh inspection improve the odds, but cannot guarantee a successful auto-rig.
- The Modly integration talks to its local loopback API. OFFIC8 Studio reads Modly's active port from `%APPDATA%\\Modly\\api-port` and can launch the standard Windows installation. Modly is installed separately; no paid cloud generation is required by this integration.
- The AMD RX 580 is an older GPU generation and may not be supported by current Modly ROCm builds. CPU execution depends on the chosen model and can be extremely slow.
