Model
    architecture        lfm3                  
    parameters          1.73B                 
    context length      262144                
    embedding length    2048                  
    quantization        BF16                  
    template source     gguf_chat_template    

  Capabilities
    tools         
    thinking      
    completion    

  Parameters
    num_ctx           32768                 
    repeat_penalty    1.1                   
    stop              "<|startoftext|>"     
    stop              "<|im_start|>"        
    stop              "<|im_end|>"          
    stop              "<think>"             
    stop              "<|im_start|>user"    
    temperature       0.1                   
    top_k             50                    
    top_p             0.95
