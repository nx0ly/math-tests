use std::ops;

struct Vector {
    magnitude: f32,
    direction: f32,
    components: Vec<f32>,
}

enum VectorScalarCombination {
    Vector(Vector),
    Scalar(f32),
}

impl Vector {
    fn new(components: Vec<f32>, length: f32, dir: f32) -> Self {
        Vector {
            magnitude: length,
            direction: dir,
            components,
        }
    }

    fn scale_by_scalar(&mut self, scalar: f32) {
        // NOTE: multithreading might not always be necessary. if not, replace `par_iter_mut` with `iter_mut`.
        self.components.iter_mut().for_each(|v| *v *= scalar);
    }

    // no clue why i made this accept vecs
    // whatever who cares
    fn dot_product(&self, others: Vec<Vector>) -> Result<f32, String> {
        if others
            .iter()
            .any(|v| v.components.len() != self.components.len())
        {
            return Err(
                "Vector dimensions are not consistent when calling dot product.".to_string(),
            );
        }

        let dot = others
            .iter()
            .map(|a| {
                a.components
                    .iter()
                    .zip(&self.components)
                    .map(|(a, b)| a * b)
                    .sum::<f32>()
            })
            .sum::<f32>();

        Ok(dot)
    }

    fn cross_product(&self, other: &Vector) -> Result<VectorScalarCombination, String> {
        if self.components.len() != other.components.len() {
            return Err("Vectors must have same dimensions in cross product".to_string());
        }

        match self.components.len() {
            2 => {
                let scalar = self.components[0] * other.components[1]
                    - self.components[1] * other.components[0];
                Ok(VectorScalarCombination::Scalar(scalar))
            }

            3 => {
                // https://www.mathsisfun.com/algebra/vectors-cross-product.html
                let res = vec![
                    self.components[1] * other.components[2]
                        - self.components[2] * other.components[1],
                    self.components[2] * other.components[0]
                        - self.components[0] * other.components[2],
                    self.components[0] * other.components[1]
                        - self.components[1] * other.components[0],
                ];

                let magnitude = (res[0].powi(2) + res[1].powi(2) + res[2].powi(2)).sqrt();
                let direction = if magnitude != 0. {
                    (res[1]).atan2(res[0])
                } else {
                    0.
                };

                Ok(VectorScalarCombination::Vector(Vector::new(
                    res, magnitude, direction,
                )))
            }

            _ => Err("Cross product is not handled for dimensions higher than 3".to_string()),
        }
    }
}
/* polar to cartesian for 2d
impl ops::Add<Vector> for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Self::Output {
        let (sx, sy) = (
            self.magnitude * self.direction.cos(),
            self.magnitude * self.direction.sin(),
        );
        let (rx, ry) = (
            rhs.magnitude * rhs.direction.cos(),
            rhs.magnitude * rhs.direction.sin(),
        );

        let (nx, ny) = (sx + rx, sy + ry);
        let direction = ny.atan2(nx);

        Vector::new(vec![nx, ny], dist(nx, ny), direction)
    }
}
*/

impl ops::Add<Vector> for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Self::Output {
        let res: Vec<f32> = rhs
            .components
            .iter()
            .zip(self.components.iter())
            .map(|(a, b)| a + b)
            .collect();

        let length = if res.len() == 2 {
            dist(res[0], res[1])
        } else {
            0.0
        };

        let dir = if res.len() == 2 {
            res[1].atan2(res[0])
        } else {
            0.0
        };
        Vector::new(res, length, dir)
    }
}

impl ops::Sub<Vector> for Vector {
    type Output = Vector;

    fn sub(self, rhs: Vector) -> Self::Output {
        let res: Vec<f32> = rhs
            .components
            .iter()
            .zip(self.components.iter())
            .map(|(a, b)| b - a)
            .collect();

        let length = if res.len() == 2 {
            dist(res[0], res[1])
        } else {
            0.0
        };

        let dir = if res.len() == 2 {
            res[1].atan2(res[0])
        } else {
            0.0
        };
        Vector::new(res, length, dir)
    }
}

impl ops::Mul<Vector> for Vector {
    type Output = VectorScalarCombination;

    fn mul(self, rhs: Vector) -> Self::Output {
        // TODO: Fix, allow different dimensions to multiply by returning it in a matrix.
        if self.components.len() != rhs.components.len() {
            panic!("Cannot multiply vectors with different dimensions currently.")
        } else {
            match self.cross_product(&rhs) {
                Ok(v) => v,
                Err(e) => panic!("Error while doing cross product: {}", e),
            }
        }
    }
}

fn dist(a: f32, b: f32) -> f32 {
    (a.powi(2) + b.powi(2)).sqrt()
}

fn main() {
    println!("Hello, world!");
}
