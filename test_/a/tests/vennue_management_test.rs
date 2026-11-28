use a::attractions::{MovieTheater, Museum, TicketSeller};
use a::management::VenueManagement;
use pretty_assertions::assert_eq;
use rstest::{fixture, rstest};

///section 426 Fixtures with rstest Crate
#[fixture]
fn museum_with_three_paintings() -> Museum {
    let mut museum = Museum::new();
    museum.buy_painting("Mona Lisa", 1000);
    museum.buy_painting("Starry Night", 500);
    museum.buy_painting("The Scream", 750);
    museum
}
#[fixture]
fn museum_management(museum_with_three_paintings: Museum) -> VenueManagement<Museum> {
    VenueManagement::new(museum_with_three_paintings)
}

#[fixture]
fn movie_theater_with_1_movie() -> MovieTheater {
    let mut movie_theater = MovieTheater::new();
    movie_theater.add_movie("Inception");
    movie_theater
}

#[fixture]
fn movie_theater_management(
    movie_theater_with_1_movie: MovieTheater,
) -> VenueManagement<MovieTheater> {
    VenueManagement::new(movie_theater_with_1_movie)
}

#[test]
fn test_venue_management_interacts_with_venue() {
    let mut museum = Museum::new();
    museum.buy_painting("Starry Night", 500);
    let mut management = VenueManagement::new(museum);
    management.make_money();
    assert_eq!(management.get_venue().get_revenue(), 525);
}

#[rstest]
fn rstest_venue_management_interacts_with_venue(museum_with_three_paintings: Museum) {
    let mut venue_management = VenueManagement::new(museum_with_three_paintings);
    venue_management.make_money();
    assert_eq!(venue_management.get_venue().get_paintings().len(), 3);
    assert_eq!(
        venue_management.get_venue().get_revenue(),
        1000 + 500 + 750 + 25
    );
}
#[rstest]
fn rstest_movie_theater_management_interacts_with_venue(
    movie_theater_management: VenueManagement<MovieTheater>,
) {
    let mut venue_management = movie_theater_management;
    venue_management.make_money();
    assert_eq!(venue_management.get_venue().get_movies().len(), 1);
    assert_eq!(venue_management.get_venue().get_sales(), 10);
}
