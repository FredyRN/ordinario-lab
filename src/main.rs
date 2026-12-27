use std::fmt;
use std::rc::Rc;

struct Author {
    name: String,
    movies: u8,
}

struct Genre {
    genre: String,
    description: String,
}

struct Movie {
    name: String,
    duration: u8,
    author: Rc<Author>,
    genre: Rc<Genre>,
    year: u16,
}

impl fmt::Display for Movie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Película: {}, Autor: {} [Películas: {}], {} min. Género: {} ({}). Año: {}",
            self.name,
            self.author.name,
            self.author.movies,
            self.duration,
            self.genre.genre,
            self.genre.description,
            self.year
        )
    }
}

fn main() {
    let fredyr_n: Rc<Author> = Rc::new(Author {
        name: String::from("Fredy Rodriguez N."),
        movies: 3,
    });
    let karol_chavarro: Rc<Author> = Rc::new(Author {
        name: String::from("Karol T. Chavarro"),
        movies: 5,
    });
    let animation: Rc<Genre> = Rc::new(Genre {
        genre: String::from("Animation"),
        description: String::from("Tipo de película o animación gráfica en capítulos cortos."),
    });
    let movies: Vec<Movie> = vec![
        Movie {
            name: String::from("White nights"),
            duration: 90,
            author: Rc::clone(&fredyr_n),
            genre: Rc::clone(&animation),
            year: 1995,
        },
        Movie {
            name: String::from("Biology one"),
            duration: 120,
            author: Rc::clone(&karol_chavarro),
            genre: Rc::clone(&animation),
            year: 2025,
        },
        Movie {
            name: String::from("Biology two"),
            duration: 90,
            author: Rc::clone(&karol_chavarro),
            genre: Rc::clone(&animation),
            year: 2025,
        },
    ];
    for movie in movies {
        println!("{movie}");
    }
}
