//! ARA 951 · Destilação de Modelos — modelos grandes ensinando modelos
//! leves, 100% local em português.
//!
//! SIMULAÇÃO ROTULADA: o "professor" é um classificador de protótipos e o
//! "aluno" é uma redezinha MLP de brinquedo sobre dados sintéticos. Não são
//! LLMs reais, não há pesos baixados nem rede. O que é real é a matemática
//! da destilação: rótulos suaves com temperatura, perda combinada
//! (KL suave × entropia cruzada dura) e gradiente descendente de verdade.
//! Só stdlib: nenhuma crate externa; o servidor escuta apenas 127.0.0.1.

pub mod destilacao;
pub mod grafico;
pub mod json;
pub mod web;
