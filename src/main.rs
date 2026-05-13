#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    //box: Se usa para asignar memoria en el heap
    //es obligatorio en estructuras recursivas como un arbol porque rust
    //necesita conocer el tamaño exact de la estructura en  tiempo de copilacion
    //box proporciona un tamaño fijo (el tamaño de puntero)
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    //ad_ref() convierte un &Option<T> en un Option<%T>
    //permite mirar (tomar prestado)el contenido del Option por referencia
    //sin tomar pesesion (ownership) de el, evitando mover el valor original
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    //take() extrae el valor dentro del Option y deja un None en su lugar
    //esto permite tomar posesion temporal del subarbol para
    //para modificar sus enlances, sin dejar la estructura original en un estado valido
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;
    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo;
    }
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);
    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}

fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!("{:indent$}[ISBN: {}] {}", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1);
    }
}

fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    match nodo {
        Some(n) => {
            if isbn == n.libro.isbn {
                Some(&n.libro)
            } else if isbn < n.libro.isbn {
                buscar(&n.izquierdo, isbn)
            } else {
                buscar(&n.derecho, isbn)
            }
        }
        None => None,
    }
}

fn encontrar_min_libro(nodo: &Nodo) -> Libro {
    match &nodo.izquierdo {
        Some(izq) => encontrar_min_libro(izq),
        None => nodo.libro.clone(),
    }
}

fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None,
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        if nodo.izquierdo.is_none() {
            return nodo.derecho;
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo
        }

        let libro_sucesor = encontrar_min_libro(nodo.derecho.as_ref().unwrap());
        let isbn_sucesor = libro_sucesor.isbn;

        nodo.libro = libro_sucesor;
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 {
        let balance_izq = obtener_balance(nodo.izquierdo.as_ref().unwrap());

        if balance_izq >= 1 {
            return Some(rotar_derecha(nodo));
        }

        else {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }

    if balance < -1 {
        let balance_der = obtener_balance(nodo.derecho.as_ref().unwrap());

        if balance_der <= 0 {
            return Some(rotar_izquierda(nodo));
        }

        else {
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

fn contar_nodos(nodo: &Option<Box<Nodo>>) -> usize {
    match nodo {
        Some(n) => 1 + contar_nodos(&n.izquierdo) + contar_nodos(&n.derecho),
        None => 0,
    }
}

fn encontrar_max_libros(nodo: &Option<Box<Nodo>>) -> Option<&Libro> {
    match nodo {
        Some(n) => {
            if n.derecho.is_none() {
                encontrar_max_libros(&n.derecho)
            } else {
                Some(&n.libro)
            }
        }
        None => None,
    }
}

fn obtener_estadisticas(nodo: &Option<Box<Nodo>>) -> (i32, usize, Option<&Libro>) {
    let altura_total = obtener_altura(nodo);
    let total_nodos = contar_nodos(nodo);
    let libro_maximo = encontrar_max_libros(nodo);

    (altura_total, total_nodos, libro_maximo)
}

/*
en Rust las reglas de Ownership prohíben mover un nodo directamente porque la estructura original quedaría inválida
take() nos salva sacando el valor (Box<Nodo>) y dejando un None temporal y seguro en su lugar
esto nos da control total para modificar los enlaces (izquierdo/derecho) sin tener que clonar datos en memoria
así evitamos que el compilador tire errores del Borrow Checker al intercambiar los punteros
al final, simplemente reasignamos el nodo ya modificado a su nueva posición en el árbol de forma segura
 */

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"),
        (20, "1984"),
        (30, "Hamlet"),
        (5, "Fahrenheit 451"),
        (2, "La Odisea"),
        (25, "El Principito"),
    ];
    println!("--- Sistema de Inventario de Libreria (AVL) ---");
    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }
    imprimir(&raiz, 0);


    // --- ESPACIO PARA TUS PRUEBAS ---

    println!("\nFase 2: pruebas de busqueda");
    let isbn_buscado = 20;
    match buscar(&raiz, isbn_buscado) {
        Some(libro) => println!("Libro encontrado ->  '{}' (ISBN: {})", libro.titulo, libro.isbn),
        None => println!("Error el libro con ISBN {} no se encontro", isbn_buscado)
    }
    let isbn_inexistente = 99;
    match buscar(&raiz, isbn_inexistente) {
        Some(libro) => println!("Libro encontrado -> '{}' (ISBN: {})", libro.titulo, libro.isbn),
        None => println!("El libro con ISBN {} no existe en el catalogo", isbn_inexistente),
    }

    println!("\nFase 3: pruebas de eliminacion");

    println!("Eliminando ISBN 5 (Nodo Hoja)...");
    raiz = eliminar(raiz.take(), 5);
    imprimir(&raiz, 0);

    println!("\nEliminando ISBN 10 (Nodo que fuerza un re-balanceo de la raíz)...");
    raiz = eliminar(raiz.take(), 10);
    imprimir(&raiz, 0);

    println!("\nFase 4: estadisticas del catalogo (Opción B)");

    let (altura, nodos, max_libro) = obtener_estadisticas(&raiz);

    println!("altura total del arbol: {}", altura);
    println!("numero total de nodos (libros): {}", nodos);

    if let Some(libro) = max_libro {
        println!("libro con el ISBN más alto: '{}' (ISBN: {})", libro.titulo, libro.isbn);
    } else {
        println!("el catálogo está vacío.");
    }
}