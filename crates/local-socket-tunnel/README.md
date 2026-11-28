# Local Socket Tunnel

This is a pool of local sockets used to pretend to be game clients for transmitting messages to another source "tunneling" them to a different destination

In the original Pocket Relay implementation this was transmitted over a UDP socket or the upgraded HTTP tunnel connection and authenticated itself with an association token. In this implementation the backend is generic and consumes and produces through in-memory channels.
