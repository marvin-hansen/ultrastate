\* SPDX-License-Identifier: Apache-2.0
---- MODULE CoverCluster ----
(* Self-contained cluster fixture for covering-eligibility tests. *)
EXTENDS Integers, Sequences
VARIABLES nodes, net, hist
Id == 0..1
Node == [me : Id, v : 0..1]
Message == [tag : {"Push"}, to : Id, v : 0..1]
LocalEvent == [tag : {"Bump"}] \cup [tag : {"Tell"}, to : Id]
Event == LocalEvent \cup Message
InitNode(p) == [me |-> p, v |-> 0]
Quiet(s) == [node |-> s, out |-> <<>>]
Helper(s) == s
Step(s, e) ==
  CASE e.tag = "Bump" -> Quiet(Helper([s EXCEPT !.v = 1]))
    [] e.tag = "Tell" -> [node |-> s, out |-> <<[tag |-> "Push", to |-> e.to, v |-> s.v]>>]
    [] e.tag = "Push" -> Quiet([s EXCEPT !.v = e.v])
Range(sq) == {sq[i] : i \in DOMAIN sq}
TypeOK == /\ nodes \in [Id -> Node] /\ net \subseteq Message /\ hist \in [Id -> SUBSET (0..1)]
Init == /\ nodes = [p \in Id |-> InitNode(p)]
        /\ net = {}
        /\ hist = [p \in Id |-> {}]
NetHelper == net
Take(p, e) ==
  LET r == Step(nodes[p], e)
  IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
      /\ nodes' = [nodes EXCEPT ![p] = r.node]
      /\ net' = net \cup Range(r.out)
      /\ hist' = IF r.node.v = nodes[p].v THEN hist ELSE [hist EXCEPT ![p] = @ \cup {r.node.v}]
Next == \E p \in Id :
          \/ \E e \in LocalEvent : Take(p, e)
          \/ \E m \in net : m.to = p /\ Take(p, m)
SafeClaim == \A p \in Id : nodes[p].v \in 0..1
DirectNetClaim == net = {}
IndirectNetClaim == NetHelper = {}
ParamClaim(x) == nodes[x].v = 0
====
