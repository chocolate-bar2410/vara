#include <iostream>

extern "C" {
    __declspec(dllexport) int add(int a, int b){
        return a + b;
    }
    __declspec(dllexport) const char* get_message(){
        return "hello world";
    }
}