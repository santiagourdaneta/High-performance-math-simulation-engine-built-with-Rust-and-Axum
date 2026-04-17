use nalgebra::{Matrix3, Vector3};
use nalgebra::{DMatrix, DVector};

pub struct PhysicsEngine;

impl PhysicsEngine {
    // Simulación de rotación en 3D para la UI usando matrices
    pub fn calculate_state(input: f64) -> f64 {
        let angle = input.to_radians();
        let rotation_matrix = Matrix3::new(
            angle.cos(), -angle.sin(), 0.0,
            angle.sin(),  angle.cos(), 0.0,
            0.0,          0.0,         1.0,
        );
        let initial_vector = Vector3::new(1.0, 0.0, 0.0);
        let result = rotation_matrix * initial_vector;
        result.x // Devolvemos el componente transformado
    }
}

// Validación de tipo fuerte para Química
#[allow(dead_code)]
pub struct ChemicalCompound {
    pub ph: f64,
}

impl ChemicalCompound {
    pub fn validate(ph: f64) -> Result<Self, &'static str> {
        if ph >= 0.0 && ph <= 14.0 {
            Ok(Self { ph })
        } else {
            Err("Inestabilidad química: pH fuera de rango físico.")
        }
    }
}


#[allow(dead_code)]
pub struct LinearOptimizer;

impl LinearOptimizer {
    /// Maximizar Z = C^T * X sujeto a A*X <= B
    pub fn optimize_resources(c: Vec<f64>, a: Vec<f64>, b: Vec<f64>) -> Option<DVector<f64>> {
        let rows = b.len();
        let cols = c.len();
        
        // Creamos la matriz del Tableau de Simplex
        // Incluye variables de holgura (slack variables)
        let mut tableau = DMatrix::zeros(rows + 1, cols + rows + 1);
        
        // 1. Configurar restricciones
        for i in 0..rows {
            for j in 0..cols {
                tableau[(i, j)] = a[i * cols + j];
            }
            tableau[(i, cols + i)] = 1.0; // Variable de holgura
            tableau[(i, cols + rows)] = b[i]; // Lado derecho (B)
        }
        
        // 2. Configurar función objetivo
        for j in 0..cols {
            tableau[(rows, j)] = -c[j];
        }

        // 3. Iteraciones de pivoteo (Simplificado)
        // Buscamos la columna con el valor más negativo en la última fila
        while let Some(col_pivot) = Self::find_pivot_column(&tableau, rows, cols + rows) {
            let row_pivot = Self::find_pivot_row(&tableau, col_pivot, rows)?;
            Self::pivot(&mut tableau, row_pivot, col_pivot);
        }

        // Retornar el vector de solución X óptimo
        Some(tableau.column(cols + rows).rows(0, cols).into_owned())
    }

    fn find_pivot_column(tableau: &DMatrix<f64>, row_count: usize, col_count: usize) -> Option<usize> {
        let last_row = tableau.row(row_count);
        last_row.iter().take(col_count).enumerate()
            .filter(|(_, &val)| val < 0.0)
            .min_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
            .map(|(idx, _)| idx)
    }

    fn find_pivot_row(tableau: &DMatrix<f64>, col: usize, rows: usize) -> Option<usize> {
        let mut min_ratio = f64::MAX;
        let mut pivot_row = None;

        for i in 0..rows {
            let val = tableau[(i, col)];
            if val > 0.0 {
                let ratio = tableau[(i, tableau.ncols() - 1)] / val;
                if ratio < min_ratio {
                    min_ratio = ratio;
                    pivot_row = Some(i);
                }
            }
        }
        pivot_row
    }

    fn pivot(tableau: &mut DMatrix<f64>, row: usize, col: usize) {
        let pivot_val = tableau[(row, col)];
        // Normalizar fila pivote
        let mut target_row = tableau.row_mut(row);
        target_row /= pivot_val;

        // Eliminar otras celdas de la columna
        for i in 0..tableau.nrows() {
            if i != row {
                let factor = tableau[(i, col)];
                let pivot_row_vals = tableau.row(row).into_owned();
                let mut row_to_change = tableau.row_mut(i);
                row_to_change -= pivot_row_vals * factor;
            }
        }
    }
}