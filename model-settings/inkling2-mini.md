Model
    architecture        inkling2_loop         
    parameters          26.1B                 
    context length      1048576               
    embedding length    2304                  
    quantization        IQ3_S                 
    template source     gguf_chat_template    

  Capabilities
    tools         
    completion    
    vision        

  Projector
    architecture        clip       
    parameters          318.26M    
    embedding length    1024       
    dimensions          2304       

  Parameters
    top_p               1                                     
    min_p               0                                     
    num_ctx             65536                                 
    presence_penalty    0                                     
    repeat_penalty      1                                     
    stop                "<|message_system|>"                  
    stop                "<|content_text|>"                    
    stop                "<|end_message|>"                     
    stop                "<|message_user|>"                    
    stop                "<|message_model|>"                   
    stop                "<|content_model_end_sampling|>"      
    stop                "<|message_user|><|content_text|>"    
    temperature         1                                     
    top_k               50  
