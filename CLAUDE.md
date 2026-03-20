# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose

This is a multi-language legacy code kata. The goal is to write tests for `TripService` until you have 100% coverage, then refactor the code so that both tests and production code clearly express the business rules.

**Business rules:**
- Users must be logged in to see trip content
- Users can only see a friend's trips if they are friends
- If not logged in, the code throws `UserNotLoggedInException`

**Key constraint:** You cannot change production code that is not yet covered by tests. If you need to modify code to make it testable, use only automated IDE refactorings. Do not change the public interface of `TripService` and do not introduce state into it.

## Architecture

Each language implementation follows the same pattern:

- **`TripService`** — the legacy class under test. Contains `getTripsByUser(user)` which has hard-wired static/singleton dependencies.
- **`UserSession`** — singleton/static collaborator that returns the currently logged-in user. Throws `CollaboratorCallException` (or equivalent) if called during unit tests.
- **`TripDAO`** — static/singleton collaborator that queries trips from the database. Also throws if called during unit tests.
- **`User`** — holds a list of friends and trips.
- **`Trip`** — simple value object.

The core testing challenge: `TripService` calls `UserSession` and `TripDAO` directly (static calls or singleton access), so tests must break these dependencies via subclassing, dependency injection, or monkey-patching — depending on the language.

## Commands by Language

### TypeScript
```bash
cd TypeScript
npm install
npm test                    # runs lint then jest
npm run watch               # jest in watch mode
```
Test file: `TypeScript/test/TripServiceShould.test.ts`

### Java
```bash
cd java/trip-service-kata
mvn test                    # run all tests
mvn test -Dtest=TripServiceTest   # run single test class
```

### Kotlin
```bash
cd kotlin/trip-service-kata
mvn test
```

### Python
```bash
cd python
python -m pytest            # if tests exist
```
Single-file kata: `python/tripservice.py`

### Go
```bash
cd go
go test ./...
```

### Rust
```bash
cd rust/trip-service-kata
cargo test
```

### Dart
```bash
cd dart
dart test
```

### Bash
```bash
cd bash
curl -s https://bashunit.typeddevs.com/install.sh | bash -s lib  # install dependency
lib/bashunit tests                                                 # run tests
```

### C#
```bash
cd c#/TripServiceKata
dotnet test
```

### PHP
```bash
cd php
composer install
./vendor/bin/phpunit
```

### Ruby
```bash
cd ruby
bundle install
bundle exec rspec
```

### Scala
```bash
cd scala/trip_service_kata
sbt test
```
