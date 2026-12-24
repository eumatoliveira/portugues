#include <iostream>
#include <variant>
#include <string>
int main(){
  std::variant<double,std::string> resultado = 0.0;
  for(int i=0;i<1;++i){
    resultado = (8 + 9 + 10) / 3.0;
    std::visit([](const auto& v){std::cout << v << std::endl;}, resultado);
}
}