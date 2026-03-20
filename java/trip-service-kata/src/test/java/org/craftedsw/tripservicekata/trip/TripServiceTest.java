package org.craftedsw.tripservicekata.trip;

import static org.hamcrest.MatcherAssert.assertThat;
import static org.hamcrest.Matchers.contains;
import static org.hamcrest.Matchers.empty;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.util.List;

import org.craftedsw.tripservicekata.exception.UserNotLoggedInException;
import org.craftedsw.tripservicekata.user.User;
import org.junit.jupiter.api.Test;

public class TripServiceTest {

    private static final User GUEST = null;
    private static final User REGISTERED_USER = new User();
    private static final User ANOTHER_USER = new User();
    private static final Trip TRIP_TO_BALI = new Trip();

    @Test
    void should_throw_when_user_is_not_logged_in() {
        TripService service = tripServiceWith(GUEST);
        assertThrows(UserNotLoggedInException.class, () -> service.getTripsByUser(ANOTHER_USER));
    }

    @Test
    void should_return_no_trips_when_logged_in_user_is_not_a_friend() throws Exception {
        User targetUser = new User();
        targetUser.addTrip(TRIP_TO_BALI);

        TripService service = tripServiceWith(REGISTERED_USER);
        List<Trip> trips = service.getTripsByUser(targetUser);

        assertThat(trips, empty());
    }

    @Test
    void should_return_trips_when_logged_in_user_is_a_friend() throws Exception {
        User targetUser = new User();
        targetUser.addFriend(REGISTERED_USER);
        targetUser.addTrip(TRIP_TO_BALI);

        TripService service = tripServiceReturningTripsFor(REGISTERED_USER, targetUser);
        List<Trip> trips = service.getTripsByUser(targetUser);

        assertThat(trips, contains(TRIP_TO_BALI));
    }

    // --- test doubles ---

    private TripService tripServiceWith(User loggedUser) {
        return new TripService() {
            @Override
            protected User getLoggedUser() {
                return loggedUser;
            }
        };
    }

    private TripService tripServiceReturningTripsFor(User loggedUser, User targetUser) {
        return new TripService() {
            @Override
            protected User getLoggedUser() {
                return loggedUser;
            }

            @Override
            protected List<Trip> findTripsByUser(User user) {
                return user.trips();
            }
        };
    }
}
