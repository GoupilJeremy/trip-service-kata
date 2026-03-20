package org.craftedsw.tripservicekata.trip;

import java.util.ArrayList;
import java.util.List;

import org.craftedsw.tripservicekata.exception.UserNotLoggedInException;
import org.craftedsw.tripservicekata.user.User;
import org.craftedsw.tripservicekata.user.UserProvider;

public class TripService {

	private final UserProvider userProvider;
	private final TripRepository tripRepository;

	public TripService(UserProvider userProvider, TripRepository tripRepository) {
		this.userProvider = userProvider;
		this.tripRepository = tripRepository;
	}

	public List<Trip> getTripsByUser(User user) throws UserNotLoggedInException {
		User loggedUser = userProvider.getLoggedUser();
		if (loggedUser == null) {
			throw new UserNotLoggedInException();
		}
		return user.isFriendWith(loggedUser)
				? tripRepository.findTripsByUser(user)
				: new ArrayList<>();
	}

}
