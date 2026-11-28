pub trait TicketSeller {
    fn sell_ticket(&mut self);
}

impl TicketSeller for Museum {
    fn sell_ticket(&mut self) {
        if self.has_impressive_collection() {
            self.revenue += 35;
        } else {
            self.revenue += 25;
        }
    }
}

impl TicketSeller for MovieTheater {
    fn sell_ticket(&mut self) {
        self.sales += 10;
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Museum {

    paintings: Vec<String>,
    revenue: u32,
}

impl Museum {
    const MAXIMUM_CAPACITY: usize = 3;
    /// Create a new Museum instance
    /// Section 424 Document tests
    /// # Example
    /// ```
    /// use a::attractions::Museum;
    ///
    /// let mut museum = Museum::new();
    /// assert!(museum.get_revenue() == 0);
    /// assert!(museum.get_paintings().is_empty());
    /// ```
    pub fn new() -> Self {
        Museum {
            paintings: Vec::new(),
            revenue: 0,
        }
    }
    /// Buy a painting and add it to the museum's collection.
    ///
    /// # Example
    /// ```
    /// use a::attractions::Museum;
    /// let mut museum = Museum::new();
    /// museum.buy_painting("Mona Lisa", 1000);
    /// assert_eq!(museum.get_revenue(), 1000);
    /// assert_eq!(museum.get_paintings().len(), 1);
    /// ```
    pub fn buy_painting (&mut self, painting: &str, price: u32) {
        if self.paintings.len() >= Self::MAXIMUM_CAPACITY {
            panic!("Museum does not have storage space for another painting.");
        }
        self.paintings.push(painting.to_string());
        self.revenue += price;
    }
    pub fn get_revenue(&self) -> u32 {
        self.revenue
    }
    pub fn get_paintings(&self) -> &Vec<String> {
        &self.paintings
    }
    pub fn has_impressive_collection(&self) -> bool {
        self.paintings.len() > 2
    }


}
#[derive(Debug, Clone)]
pub struct MovieTheater {
    movies: Vec<String>,
    sales: u32,
}
impl MovieTheater {
    pub fn new() -> Self {
        MovieTheater {
            movies: Vec::new(),
            sales: 0,
        }
    }
    pub fn add_movie(&mut self, movie: &str) {
        self.movies.push(movie.to_string());
    }

    pub fn get_sales(&self) -> u32 {
        self.sales
    }
    pub fn get_movies(&self) -> &Vec<String> {
        &self.movies
    }
}

/// An assertion is a verification that a statement is valid.
/// To assert means to state a fact.
///
/// A regression is a bug introduced into working software.
///
/// A test is a plain Rust function  annotated with a #[test] attribute.
///
/// cargo test to run the test suite, shortcut is cargo t.
///
#[test]
fn museum_sells_ticket_to_increase_revenue() {
    let mut museum = Museum::new();
    museum.sell_ticket();
    assert_eq!(museum.get_revenue(), 25);
    museum.sell_ticket();
    assert_eq!(museum.get_revenue(), 50);
}
/*#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tst() {
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        assert_eq!(museum.get_revenue(), 1000);
    }
}*/
/// section 408
/// A Unit test targets a small component of a program in isolation.
///
/// An integration test tests the interaction of multiple components within the program.
#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_museum_revenue() {
        let mut museum = Museum::new();
        museum.buy_painting("Starry Night", 500);
        assert_eq!(museum.get_revenue(), 500);
        museum.sell_ticket();
        assert_eq!(museum.get_revenue(), 525);
    }

    #[test]
    fn test_impressive_collection() {
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        museum.buy_painting("The Scream", 800);
        assert!(!museum.has_impressive_collection());
        museum.buy_painting("Guernica", 1200);
        assert!(museum.has_impressive_collection());
    }

    /// section 409 test failure
    #[test]
    fn test_failure() {
        let mut museum = Museum::new();
        museum.sell_ticket();
        museum.sell_ticket();
        //assert_eq!(museum.get_revenue(), 25,"The revenue from selling 1 ticket did not match expectation !"); // This assertion will fail, as
        assert_eq!(museum.get_revenue(), 50,"The revenue from selling 1 ticket did not match expectation !");
    }
    /// section 410 The assert! Macro
    ///
    /// The assert! macro validated that some condition or value is true.
    #[test]
    fn museum_can_have_impressive_collection() {
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        museum.buy_painting("The Scream", 800);
        museum.buy_painting("Guernica", 1200);
        assert!(museum.has_impressive_collection(), "The museum did not have an impressive collection despite having 3 paintings.");
    }
    /// section 411 Testing inequality with the assert_ne! Macro
    ///
    /// The assert_ne! macro validates that two values are not equal.
    #[test]
    fn museum_revenue_is_not_zero() {
        let mut museum = Museum::new();
        museum.sell_ticket();
        assert_ne!(museum.get_revenue(), 0);
    }
 kl.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             0       /// section 412 The pretty_assertions crate
    #[test]
    fn museum_revenue_is_not_zero_with_pretty_assertions() {
        let mut museum = Museum::new();
        museum.sell_ticket();
        assert_ne!(museum.get_revenue(), 0);
    }
    #[test]
    fn hashmaps_test(){
        let mut one = std::collections::HashMap::new();
        one.insert("a", 1);
        one.insert("b", 2);
        let mut two = std::collections::HashMap::new();
        two.insert("a", 1);
        two.insert("b", 2);
        assert_eq!(one, two);
    }
    /// Section 413 Trait requirements for Types  in Testing.
    #[test]
    fn new_museum_are_equal() {
        let mut museum1 = Museum::new();
        //museum1.sell_ticket();
        let museum2 = Museum::new();
        assert_eq!(museum1, museum2, "Two museums with different revenue should not be equal: \n museum1: {:?}, museum2: {:?}", museum1, museum2);
    }
    /// section 415 The should_panic attribute.
    #[test]
    #[should_panic(expected = "Museum does not have storage space for another painting.")]
    fn museum_prohibits_adding_painting_when_capacity_has_been_reached() {
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        museum.buy_painting("The Scream", 800);
        museum.buy_painting("Guernica", 1200);
        museum.buy_painting("The Scream", 800);
    }
    #[test]
    #[should_panic]
    fn museum_prohibits_adding_painting_when_capacity_has_been_reached_2() {
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        museum.buy_painting("The Scream", 800);
        museum.buy_painting("Guernica", 1200);
        museum.buy_painting("The Scream", 800);
    }

    /// Section 416 Using Result enum in tests
    #[test]
    fn result_example() -> Result<(), String> {
        let mut museum = Museum::new();
        museum.sell_ticket();
        if museum.get_revenue() != 25 {
            return Err(format!("Expected revenue to be 25, but got {}", museum.get_revenue()));
        }
        Ok(())
    }
    #[test]
    fn result_example_2() -> Result<(), String> {
        let mut museum = Museum::new();
        museum.sell_ticket();
        if museum.get_revenue() != 25 {
            return Err(format!("Expected revenue to be 25, but got {}", museum.get_revenue()));
        } else {
            Ok(())
        }

        //Err(format!("Expected revenue to be 25, but got {}", museum.get_revenue()))
    }
    #[test]
    fn result_example_3() -> Result<(), String> {
        let mut museum = Museum::new();
        museum.sell_ticket();
        if museum.get_revenue() == 25 {
            Ok(())
        }else {
            Err(format!("Expected revenue to be 25, but got {}", museum.get_revenue()))
        }

    }

    /// Section 417 Running A Subset of Tests
    #[test]
    fn test_sub_test() {
        let mut museum = Museum::new();
        museum.sell_ticket();
        assert_eq!(museum.get_revenue(), 25);
        // command line: cargo test test_sub_test -- --test-threads=1
    }

    /// Section 418 Ignoring Tests
    #[test]
    #[ignore]
    fn test_ignored() {
        let mut museum = Museum::new();
        museum.sell_ticket();
        assert_eq!(museum.get_revenue(), 25);
    }
    /// Section 419 Showing printed Output from Passing tests.
    #[test]
    fn test_print_success() {
        println!("Success inside the function ");
        assert!(true);
    }
    #[test]
    fn test_print_failure() {
        println!("Failure inside the function ");
        //assert!(false);
        assert!(true);
    }
    /// Section 427 Test-Driven Development
    /// Test -driven development (TDD) is a paradigm that encourages you to write your test first.
    ///
    /// Advantages of TDD include:
    /// - TDD will guarantee that you have tests for your code.
    /// - TDD reduces overtesting (writting t he same test multiple times).
    /// - TDD simplifies the complexity of both the tests and the implementation.
    #[test]
    fn museum_with_impressive_with_one_movie(){
        let mut museum = Museum::new();
        museum.buy_painting("Mona Lisa", 1000);
        museum.buy_painting("Starry Night", 500);
        museum.buy_painting("The Scream", 750);
        museum.sell_ticket();
        assert_eq!(museum.get_revenue(), 1000+500+750+35);
    }
}