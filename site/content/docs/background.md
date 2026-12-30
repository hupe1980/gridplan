+++
title = "Background"
description = "Why a street breaks: voltage, loading, phases and the neutral, simultaneity, § 14a EnWG, § 9 EEG and VDE-AR-N 4105. With an English–German glossary."
weight = 8
[extra]
search = "Why low-voltage grids break: voltage, load, § 14a"
group = "Understand"
+++

## Three ways a street breaks

A low-voltage grid leads from a substation through cables to the homes of one or a few streets. It was
built for households. Three things limit what it can carry:

- **Voltage.** Current through a cable costs voltage, so the last home gets the least. Solar systems
  push the other way: at noon the last home gets the most. EN 50160 allows 10 % around the rated voltage.
- **Loading.** A cable or transformer that carries more than its rating gets too hot. Short overloads
  do little harm; lasting ones age it.
- **Collapse.** Beyond a certain power no voltage exists at which the cable could deliver it. A fuse
  trips long before.

Long feeders mostly meet the voltage limit first, short ones with many homes the loading limit.

## Phases and the neutral

Homes are connected to three phases. A charger of 11 kW uses all of them equally, and the currents
cancel in the neutral. A one-phase device of 3.7 kW uses one, and its whole current returns through the
neutral. That costs voltage twice, on the phase and on the neutral, and only on that phase. This is why
gridplan calculates every phase and draws at random which one a device uses.

In grid data the neutral appears as the zero-sequence impedance of a cable. If the neutral returns all
unbalanced current, IEC 60909-2 gives four times the positive-sequence impedance for a neutral as large as a
phase, and `R0 = R1 + 3 RN` for a smaller one. gridplan uses this when you state the neutral's size. In
reality part of the current returns through the earth and the earth electrodes at the homes; on the
demonstration that moves the answer either way, depending on how well the homes are earthed.
[A neutral that rises](@/docs/model.md#a-neutral-that-rises)

That model refers every voltage to earth and keeps the neutral at zero. A real neutral rises: it is earthed at
the transformer and at every home (TN-C-S, IEC 60364-1), and between those earths it carries the unbalanced
current. A study that states the earthing of the homes gets the street four-wire instead. Every cable then has a
neutral of the stated size, current returns through it and the earth, and a voltage is judged between phase and
neutral, as EN 50160 does. [Four-wire](@/docs/study.md#four-wire)

## Not everything runs at once

Ten chargers of 11 kW do not draw 110 kW, because the cars come home at different times and charge for
different durations. Planning rules use a simultaneity factor for this. A factor gives one figure for a
group and says nothing about where in the street the devices are, on which phase, or how often the figure
is exceeded. gridplan draws all of that instead and counts.

Solar is the exception: on a clear day every roof feeds in at the same time.

## § 14a EnWG

Since 2024 a German grid operator may limit new heat pumps, chargers, batteries and cooling above 4.2 kW
when the grid needs it, and may not refuse their connection for lack of capacity. Each keeps at least
4.2 kW; a heat pump above 11 kW, counted with its heating element, keeps 40 % of its power. The operator still
has to reinforce the grid (BNetzA BK6-22-300, Anlage 1). In a comparison, control is therefore a bridge: it
shows how many years it buys.

## § 9 EEG

§ 9 EEG 2027 (BGBl. 2026 I Nr. 426) caps what a new rooftop solar system sends into the grid at 50 % of its rated
power: below 20 kW only without direct marketing, and until its smart meter is installed and the operator's control
test has passed; from 20 to under 100 kW for good. Above 7 kW a smart meter is mandatory (§ 29 MsbG). A cap
lowers the voltage rise at noon; it does nothing for the cold evening.

gridplan caps only what a study states under `[feed_in]`: `solar` is the share of the rated power, and the
optional `years` how long a new system stays capped after it arrives. Systems there today are not capped.
[Feed-in](@/docs/study.md#feed-in)

## § 11 (2) EnWG

From 1 January 2027 every operator has to plan with peak shaving: it leaves out up to 3 % of a year's energy of each
onshore wind and solar plant, so that no grid is built for the few hours at the very top (BGBl. 2026 I Nr. 425).
For solar, VDE FNN gives 70 % of the module power as the figure to plan with. gridplan uses
it if a study states it. [Peak shaving](@/docs/study.md#peak-shaving)

## VDE-AR-N 4105

The technical rule for generators on low voltage. Its 2026-03 edition (§5.7.2.4) has new inverters leave the
factory with the Q(U) characteristic: no reactive power from 0.97 to 1.03 of the rated voltage, then drawn in a
straight line up to the limit at 1.07, given below 0.97. The operator may set cos φ(P) instead, which draws from
half the rated power up. Systems up to 4.6 kVA reach cos φ 0.95, larger ones 0.9. Q(U) acts only where the
voltage is already high; cos φ(P) at every sunny hour, which costs losses but lowers the noon rise more.
[Reactive power](@/docs/study.md#reactive-power)

## § 19 NAV

Every charger is reported to the operator before it runs; above 12 kVA per installation it needs the operator's
consent, and the operator answers within two months of the report, giving reasons for a refusal
([§ 19 NAV](https://www.gesetze-im-internet.de/nav/__19.html)). Whether the street holds with it is the question
gridplan answers: state it as a [connection request](@/docs/study.md#connection-requests).

## § 14d EnWG

German operators of distribution grids publish a network expansion plan every two years, by 31 October, the
first in 2026. Those with fewer than 100,000 connected customers need none, unless in each of the two years
before they had to curtail more than 3 % of their onshore wind or solar power. For each measure the plan says
whether and when an investment was decided, when it is carried out, which alternatives were examined, and what
it costs ([§ 14d EnWG](https://www.gesetze-im-internet.de/enwg_2005/__14d.html)). Low voltage usually appears
as sums by period: the number of transformer stations (level 6) and the kilometres of line (level 7). gridplan
gives those two for the streets you examine. Connections of new customers, the renewal of old assets and
medium voltage come from elsewhere.

## Glossary

| Term | In the report | Meaning |
|---|---|---|
| Future | Zukunft | One way the street could develop: which home gets what and when, on which phase |
| Accepted share | zugelassener Anteil | The share of futures that may break a limit. You decide it |
| Breaks | reißt | In at least one moment a limit is passed |
| Close | knapp | 1,000 futures could not tell whether the share is above or below the accepted one |
| Feeder | Abgang | A cable from the substation and everything behind it |
| Node | Knoten | A place in the grid where cables or homes connect |
| Substation | Ortsnetzstation | Where medium voltage becomes low voltage |
| Rating | Bemessung | What a cable or transformer may carry permanently |
| Fix | Maßnahme | What could be done about the street: a second cable, a larger or regulated transformer, limits under § 14a |
| Regulated transformer | regelbarer Ortsnetztransformator | Changes its ratio under load to hold the voltage at the substation |
| Decided | beschlossen | Somebody chose this fix and said why. It replaces the cheapest in the sums |
| In service | in Betrieb | From this year on the fix is there |
| Second cable | zweites Kabel | One laid beside the existing cable; each carries half |
| Heating element | Heizstab | Electric heater inside a heat pump for very cold hours and hot water |
| Zero-sequence impedance | Nullimpedanz | How hard it is for unbalanced current to return |
| Simultaneity | Gleichzeitigkeit | The peak of a group relative to the sum of its devices |
