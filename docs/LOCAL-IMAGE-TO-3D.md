# CharaStudio local image-to-3D

Image-to-3D is local-first. Tencent Hunyuan3D remains an optional paid provider and is not required for local generation.

## Local engine

The current Windows local adapter uses [Modelado](https://github.com/alegauss/modelado), an Apache-2.0 Windows application that exposes a local `modelado-cli.exe`. Its 3D Object pipeline uses TripoSR exported to ONNX and ONNX Runtime with DirectML or CPU execution. It does not require NVIDIA CUDA.

1. Install Modelado from its [latest GitHub release](https://github.com/alegauss/modelado/releases/latest) or Microsoft Store.
2. Launch it once if needed, then return to CharaStudio and select **Refresh engine detection**.
3. Choose a reference image and use **Generate locally · Free**.
4. The first run downloads the local model files. Modelado verifies downloaded model files before using them. The generated GLB is saved under CharaStudio's application data folder and automatically imported into the workspace.

The adapter detects `%LOCALAPPDATA%\Programs\Modelado\modelado-cli.exe`, a `modelado-cli.exe` on PATH (including the Store execution alias), or an explicit `CHARASTUDIO_MODELADO_CLI` environment variable.

## Hardware expectations

Modelado documents DirectML support for AMD, Intel, and NVIDIA DirectX 12 GPUs, with CPU fallback. Its published standard-quality 3D Object measurements are approximately 2.5 GB of GPU memory and 1.8 GB of system memory on GPU, or about 4.2 GB system memory on CPU. These are upstream measurements, not a guarantee of performance on every driver or GPU. The RX 580 8 GB has enough nominal VRAM for the documented standard path; the i7 6th-generation CPU will be slower than the newer CPUs in upstream benchmarks.

Use **Automatic** first. If DirectML fails, choose **CPU only**. The explicit DirectML option is available for troubleshooting and does not promise CPU fallback.

## Output and limitations

- Local output is GLB and is imported into the CharaStudio viewport.
- A single image cannot reveal hidden surfaces; rear geometry and unseen details are estimated.
- The local TripoSR pipeline is intended for single objects, not full-body multi-view character reconstruction or production-ready animation rigs.
- The local engine and model weights are downloaded separately from CharaStudio. No reference image is sent to a cloud service by this local route.

## Optional cloud provider

Tencent Hunyuan3D remains available behind its own optional settings. It may require service entitlement and may incur usage charges. Its credentials are stored in Windows Credential Manager.
