# c2Rust

Using local LLMs to translate C to Rust. Zero-shot (no examples provided to the model). Single-try per translation, compile errors are not fed back to the model.

## Models tested:

1. ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF
2. LiquidAI/LFM3-1.7B-GGUF
3. sillykiwi/Aroow-Rust-Coder-9B-Q4_K_S-GGUF
4. prism-ml/Bonsai-27B-gguf
5. Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF
6. ornith-ai/Ornith-1.5-9B-GGUF *did not finish under 20min*


## Test Setup:

System:
Models are run on RTX 4070 with 12 GB VRAM, 16GB DDR4 (2x8 GB) @ 3466 Mhz cl18, Ryzen 5600 and a nvme SSD.

Software:
Inference via Ollama 0.40.21

Model Details:
Models were run with reccomended inference parameters at differing quants. See the Model description.

Test Run (wordfreq.c):
- Each Model is started via ```ollama run <Modelname> --verbose``` and without warmup and fresh context is given the same Task: Translate the following C code to Rust: <Content of C-file> 

*wordfreq-Test:*
1. [wordfreq.c](test-src/wordfreq_c) is written by Opus5.5 for this specific purpose and was given to each model with the task to translate it to Rust.
2. [wordfreq_neutral.c](test-src/wordfreq_neutral.c) has comments but no mention of possible hurdles and the translation to Rust.

*luggage.c-Test:*
1. [luggage.c](test-src/luggage.c) from DARPA-TRACTOR-Korpus with MIT license is commonly used for this sort of experiment. So each model gets to try it.

## Compilation:

Rust Code was compiled via ```rustc --edition 2024 wordfreq-qwen4.rs -o wordfreq-qwen4-debug``` and ```rustc --edition 2024 -O wordfreq-qwen4.rs -o wordfreq-qwen4-release```

## Evaluation:

A finished translation is followed by the attempt to compile the Rust code. If there are errors they are logged. Else the resulting machine code is evaluated by checkVectors.py (created by Opus5.5) to verify the same result as the C based machine code.


### Test Results:

only qwen4-35b-a3b managed a successfull translation. for more details check [overview.csv](overview.csv).

