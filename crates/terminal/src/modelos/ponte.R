# Liga um arquivo .R do projeto à linguagem Português. Uso interno de `rode`.
# Só usa o que já vem com o R: os dados vão e voltam em CSV.
options(scipen = 999, digits = 15, stringsAsFactors = FALSE)
pedido <- commandArgs(TRUE)
arquivo <- pedido[1]
pasta <- pedido[2]
tipos <- pedido[-(1:2)]
no <- function(nome) file.path(pasta, nome)

escrever <- function(nome, texto) {
  saida <- file(no(nome), open = "wb")
  on.exit(close(saida))
  writeBin(charToRaw(enc2utf8(paste(texto, collapse = "\n"))), saida)
}
em_json <- function(x) {
  x <- gsub("\\", "\\\\", enc2utf8(paste(x, collapse = " ")), fixed = TRUE)
  x <- gsub("\"", "\\\"", x, fixed = TRUE)
  paste0("\"", gsub("[[:cntrl:]]+", " ", x), "\"")
}
entrar <- function(i) {
  classes <- readLines(no(paste0(i, ".classes")))
  t <- read.csv(no(paste0(i, ".csv")), check.names = FALSE, na.strings = "", colClasses = classes,
                blank.lines.skip = FALSE, encoding = "UTF-8", comment.char = "")
  if (tipos[i] == "tabela") t else t[[1]]
}
como_tabela <- function(x) {
  t <- as.data.frame(x, stringsAsFactors = FALSE)
  nomes <- rownames(t)
  # Os nomes das linhas só contam quando não são 1, 2, 3...
  if (nrow(t) > 0 && !inherits(x, "table") && !all(grepl("^[0-9]+$", nomes))) {
    t <- cbind(data.frame(nome = nomes), t)
  }
  rownames(t) <- NULL
  t
}
simples <- function(x) is.atomic(x) && length(x) == 1 && is.null(dim(x))
sair <- function(x) {
  if (is.null(x)) return(escrever("tipo", "nada"))
  tipo <- "tabela"
  if (inherits(x, "lm")) x <- coef(summary(x))
  if (inherits(x, "htest")) {
    x <- data.frame(nome = c(names(x$statistic), names(x$parameter), "p.value", names(x$estimate)),
                    valor = as.numeric(c(x$statistic, x$parameter, x$p.value, x$estimate)))
  } else if (is.data.frame(x) || is.matrix(x) || (inherits(x, "table") && length(dim(x)) > 0)) {
    x <- como_tabela(x)
  } else if (is.atomic(x) && !is.null(names(x))) {
    x <- data.frame(nome = names(x), valor = as.vector(x))
  } else if (is.atomic(x) || is.factor(x)) {
    tipo <- if (length(x) == 1) "valor" else "lista"
    x <- data.frame(valor = if (is.factor(x)) as.character(x) else x)
  } else if (is.list(x) && length(x) > 0 && !is.null(names(x)) && is.null(attr(x, "class")) && all(vapply(x, simples, TRUE))) {
    x <- data.frame(nome = names(x), valor = unlist(x, use.names = FALSE))
  } else {
    escrever("resultado.txt", capture.output(print(x)))
    return(escrever("tipo", "texto"))
  }
  for (c in seq_along(x)) if (!is.numeric(x[[c]]) && !is.logical(x[[c]])) x[[c]] <- as.character(x[[c]])
  escrever("classes", vapply(x, function(v) if (is.numeric(v)) "numeric" else if (is.logical(v)) "logical" else "character", ""))
  write.csv(x, no("resultado.csv"), row.names = FALSE, na = "", fileEncoding = "UTF-8")
  escrever("tipo", tipo)
}

tryCatch({
  programa <- new.env(parent = globalenv())
  source(arquivo, local = programa, encoding = "UTF-8")
  if (!is.function(programa$principal)) {
    escrever("erro.json", "{\"tipo\":\"principal\"}")
  } else {
    sair(do.call(programa$principal, lapply(seq_along(tipos), entrar)))
  }
}, error = function(e) {
  if (inherits(e, "packageNotFoundError")) {
    escrever("erro.json", paste0("{\"tipo\":\"biblioteca\",\"nome\":", em_json(e$package), "}"))
  } else {
    escrever("erro.json", paste0("{\"tipo\":\"codigo\",\"mensagem\":", em_json(conditionMessage(e)), "}"))
  }
})
