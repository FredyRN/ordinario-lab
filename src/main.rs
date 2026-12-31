use std::fmt;
use std::rc::Rc;

struct Author {
    name: String,
    movies: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Genre {
    Anime,
    SciFi,
    Tutorial,
    Documentary,
    Other,
}

impl Genre {
    fn description(&self) -> &'static str {
        match self {
            Genre::Anime => "Tipo de película o animación gráfica en capítulos cortos.",
            Genre::SciFi => "Historias basadas en ciencia, tecnología o futuros posibles.",
            Genre::Tutorial => "Vídeos cortos en los que enseña una habilidad.",
            Genre::Documentary => "Obras enfocadas en hechos o temas de la vida real.",
            Genre::Other => "Other genre, not in the list.",
        }
    }
}

impl fmt::Display for Genre {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Genre::Anime => "Anime",
            Genre::SciFi => "Ciencia Ficción",
            Genre::Tutorial => "Tutorial",
            Genre::Documentary => "Documental",
            Genre::Other => "Otro. No especificado.",
        };
        write!(f, "{label}")
    }
}

struct Movie {
    name: String,
    duration: u8,
    author: Rc<Author>,
    genre: Genre,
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
            self.genre,
            self.genre.description(),
            self.year
        )
    }
}

fn find_movie<'a>(movies: &'a [Movie], title: &str) -> Option<&'a Movie> {
    movies.iter().find(|movie: &&Movie| movie.name == title)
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
    let movies: Vec<Movie> = vec![
        Movie {
            name: String::from("White nights"),
            duration: 90,
            author: Rc::clone(&fredyr_n),
            genre: Genre::Anime,
            year: 1995,
        },
        Movie {
            name: String::from("Biology one"),
            duration: 120,
            author: Rc::clone(&karol_chavarro),
            genre: Genre::Documentary,
            year: 2025,
        },
        Movie {
            name: String::from("Biology two"),
            duration: 90,
            author: Rc::clone(&karol_chavarro),
            genre: Genre::SciFi,
            year: 2025,
        },
        Movie {
            name: String::from("How to do maths"),
            duration: 90,
            author: Rc::clone(&karol_chavarro),
            genre: Genre::Tutorial,
            year: 2025,
        },
        Movie {
            name: String::from("The numbers"),
            duration: 90,
            author: Rc::clone(&karol_chavarro),
            genre: Genre::Other,
            year: 2025,
        },
    ];
    match find_movie(&movies, "Biology one") {
        Some(movie) => println!("Película encontrada: {}, {} minutos, por: {}", movie.name, movie.duration, movie.author.name),
        None => println!("Esta película no está en el catálogo, prueba buscando otra.")
    }
    println!(">>>>MOVIE CATALOG<<<<");
    for (index, movie) in movies.iter().enumerate() {
        println!("{}. {movie}", index+1);
    }
}
