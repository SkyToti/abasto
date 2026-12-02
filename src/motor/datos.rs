//! Lo capturado tal cual: cada celda como texto, con su número de renglón de Excel
//! (el encabezado es el renglón 1), para poder decir «renglón 245» y que la persona lo encuentre.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pedido {
    pub renglon: u32,
    pub folio: String,
    pub fecha: String,
    pub unidad: String,
    pub clave: String,
    pub descripcion: String,
    pub cantidad: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lote {
    pub renglon: u32,
    pub clave: String,
    pub descripcion: String,
    pub lote: String,
    pub caducidad: String,
    pub existencia: String,
    pub minimo: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Receta {
    pub renglon: u32,
    pub folio: String,
    pub fecha: String,
    pub unidad: String,
    pub nivel: String,
    pub clave: String,
    pub recetadas: String,
    pub surtidas: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hoja {
    Pedidos,
    Inventario,
    Recetas,
}

impl Hoja {
    pub fn nombre(self) -> &'static str {
        match self {
            Hoja::Pedidos => "Pedidos",
            Hoja::Inventario => "Inventario",
            Hoja::Recetas => "Recetas",
        }
    }
}

/// Las tres hojas. Una hoja que no vino en el archivo queda vacía y se dice en pantalla.
#[derive(Clone, Debug, Default)]
pub struct Libro {
    pub pedidos: Vec<Pedido>,
    pub inventario: Vec<Lote>,
    pub recetas: Vec<Receta>,
    /// Qué hojas trajo el archivo (los datos de ejemplo traen las tres).
    pub hojas: Vec<Hoja>,
}

impl Libro {
    pub fn renglones(&self) -> usize {
        self.pedidos.len() + self.inventario.len() + self.recetas.len()
    }

    pub fn trae(&self, h: Hoja) -> bool {
        self.hojas.contains(&h)
    }
}
