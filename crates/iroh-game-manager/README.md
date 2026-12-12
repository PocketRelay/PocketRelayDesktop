# Iroh Game Manager

## Create game

- Start iroh server for accepting connections (Could start this earlier probably easier)
- Read game attributes, initial state, ..etc
- Construct game instance and manage state in memory
- Begin dataless add to for player
    - Notify with game setup packet (Use the local tunnel sockets hardcoded addresses)
- For non private games publish to iroh gossip the matchmaking specifics of the game

## During game

- Connection to the iroh host is also responsible for pushing out game state changes to notify the other players (Admin list, Game attributes, Player state change, Join complete, Player removed)

## Matchmaking

- Subscribe to the iroh gossip topic for games and listen for a game matching the rules

## Join from matchmaking

- Start tunneled sockets for other player slots (Could start earlier)
- Use slot tunnel indexes to establish iroh connections using data available internally through the matchmaking service
    - Only the host might be available, if this is the case establish the host connection first and ask it for the information of the other players
- Begin the add player flow
    - Add user subscriptions
    - Notify all players of the join
    - Push to the internal players set
    - Notify with game setup packet

## Networking

### Host

Socket pool

- Each address in the socket pool belongs to a player
- Recieve messages from the iroh connections and dispatch them through the sockets to the game through the connection that was established by the game

### Player

Socket pool

- First address in the socket pool is the host

## Player Subscriptions

When a player "subscribes" to another player, they:

- Get an initial user added notify packet containing the players details
- Get an initial updated packet containing the flags and player ID

As long as the player is subscribed, now whenever x change (game change, hardware flags change, networking details) happens all the players
who are subscribed will get a user session extended data update packet sent to them

In our case hardware flags and networking details don't change. However, the game does change, this change is applied basically straight after the player is subscribed when joining the game
