# c2Rust

Using local LLM to translate C to Rust.

### Models tested:

1. ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF
2. LiquidAI/LFM3-1.7B-GGUF
3. sillykiwi/Aroow-Rust-Coder-9B-Q4_K_S-GGUF
4. prism-ml/Bonsai-27B-gguf
5. Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF
6. ISTA-DASLab/Inkling-2-Mini-GSQ-RCO-GGUF *did not run at all*
7. ornith-ai/Ornith-1.5-9B-GGUF *did not finish under 20min*


### Test Setup:

System:
Models are run on RTX 4070 with 12 GB VRAM, 16GB DDR4 (2x8 GB) @ 3466 Mhz cl18, Ryzen 5600 and a nvme SSD.

Software:
Inference via Ollama 0.40.21

Model Details:
Models were run with reccomended inference parameters at differing quants. See the Model description.

Test Run (wordfreq.c):
Each Model is started via ```ollama run <Modelname> --verbose``` and without warmup and fresh context is given the same Task: Translate from C to Rust: <Content of C-file> 

wordfreq-Test:
1. wordfreq.c written by Opus5.5 for this specific purpose was given to each model with the task to translate it to Rust.
2. wordfreq_neutral.c has comments but no mention of possible hurdles and the translation to Rust.
3. wordfreq_no_comments.c has no comments at all, the model has to infer the purpose and meaning of each function on its own.

luggage.c-Test:
1. luggage.c from DARPA-TRACTOR-Korpus with MIT license is commonly used for this sort of experiment. So each model gets to try it.

### Compilation:

C Code was compiled via ```gcc -std=c11 -02 -Wall -Wextra wordfreq.c -o wordfreq_c```

Rust Code was compiled via ```rustc --edition 2024 wordfreq-qwen4.rs -o wordfreq-qwen4-debug``` and ```rustc --edition 2024 -O wordfreq-qwen4.rs -o wordfreq-qwen4-release```

### Evaluation:

Each Result is trimmed of comments by the model if there are any. Then the result is compiled. If compilation was successfull the result is ran against the benchmark.


### Test Results:

only qwen4-35b-a3b managed one successfull translation. for more details check overview.csv.

