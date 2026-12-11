+++
title = "Background"
description = "Why a street breaks: voltage, loading, phases and the neutral, simultaneity and § 14a. With a glossary in English and German."
weight = 8
[extra]
group = "Understand"
+++

## Three ways a street breaks

A low-voltage grid leads from a substation through cables to the homes of one or a few streets. It was
built for households. Three things limit what it can carry:

- **Voltage.** Current through a cable costs voltage, so the last home gets the least. Solar systems
  push the other way: at noon the last home gets the most. EN 50160 gives 10 % around the rated voltage.
- **Loading.** A cable or transformer that carries more than its rating gets too hot. Short overloads
  do little harm, lasting ones age it.
- **Collapse.** Beyond a certain power no voltage exists at which the cable could deliver it. A fuse
  would trip long before.

Long feeders mostly meet the voltage limit first, short ones with many homes the loading limit.

## Phases and the neutral

Homes are connected to three phases. A charger of 11 kW uses all of them equally, and the currents
cancel in the neutral. A one-phase device of 3.7 kW uses one, and its whole current returns through the
neutral. That costs voltage twice, on the phase and on the neutral, and only on that phase. This is why
gridplan calculates every phase and draws at random which one a device uses.

In grid data the neutral appears as the zero-sequence impedance of a cable. If it returns all unbalanced
current, IEC 60909-2 gives four times the positive-sequence impedance for a neutral as large as the
phases, and for a smaller one `R0 = R1 + 3 RN`. gridplan uses this when you state the neutral's size. In
reality a part returns through the earth, so the voltage drop is a little overstated.

## Not everything runs at once

Ten chargers of 11 kW do not draw 110 kW, because the cars come home at different times and charge for
different durations. Planning rules use a simultaneity factor for this. A factor gives one figure for a
group and says nothing about where in the street the devices are, on which phase, or how often the figure
is exceeded. gridplan draws all of that instead and counts.

Solar is the exception: on a clear day every roof feeds in at the same time.

## § 14a EnWG

Since 2024 a German grid operator may limit new heat pumps, chargers, batteries and cooling above 4.2 kW
when the grid needs it, and may not refuse their connection for lack of capacity. Each keeps at least
4.2 kW; a heat pump above 11 kW, counted with its heating element, keeps 40 % of its power. The operator still has to
reinforce the grid (BNetzA BK6-22-300, Anlage 1). In a comparison control is therefore a bridge: it shows
how many years it buys.

## § 14d EnWG

German operators of distribution grids publish a network expansion plan every two years. Those with fewer than
100,000 connected customers need none, unless they had to curtail more than 3 % of their wind or solar power. For each measure the plan says whether an investment was
decided and when it is carried out, which alternatives were examined, and what it costs
([§ 14d EnWG](https://www.gesetze-im-internet.de/enwg_2005/__14d.html)). Low voltage usually appears as sums by
period: the number of transformer stations (level 6) and the kilometres of line (level 7). gridplan gives those two
for the streets you examine. Connections of new customers, the renewal of old assets and medium voltage come
from elsewhere.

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
| Regulated transformer | regelbarer Ortsnetztransformator | Changes its ratio under load to hold the voltage at the substation |
| Decided | beschlossen | Somebody chose this fix and said why. It replaces the cheapest in the sums |
| In service | in Betrieb | From this year on the fix is there |
| Second cable | zweites Kabel | One laid beside the existing cable; each carries half |
| Heating element | Heizstab | Electric heater inside a heat pump for very cold hours and hot water |
| Zero-sequence impedance | Nullimpedanz | How hard it is for unbalanced current to return |
| Simultaneity | Gleichzeitigkeit | The peak of a group relative to the sum of its devices |
