//! Forecast (CR 702.57) is a class of abilities the core knows by a flag: the card of an activated `ActivatedDef::forecast` stays
//! revealed in its owner's hand while the upkeep lasts, and `cantrip_mechanics::forecast::ability` sets the flag together with
//! "only from the hand", "only during the owner's upkeep" and "only once each turn". A card that wrote the ability by hand could
//! leave out any of them. So the flag is held here to the Oracle text, both ways, and with it the limits CR 702.57b gives.

use cantrip_api::*;

/// Whether `line` is a forecast ability itself: the word before the dash, not a line that only speaks of it.
fn is_forecast_line(line: &str) -> bool {
    line.split_once('\u{2014}').is_some_and(|(keyword, _)| keyword.trim() == "Forecast")
}

#[test]
fn forecast_abilities_are_declared_exactly_where_the_oracle_text_says_them() {
    let table = CardTable::new(cantrip_cards::all());
    let (mut said, mut wrong) = (0, Vec::new());
    for card in table.cards.iter() {
        let lines = card.text.lines().filter(|l| is_forecast_line(l)).count();
        said += lines;
        let mut flagged = 0;
        for ability in card.abilities.iter().chain(card.delayed) {
            let AbilityDef::Activated(a) = ability else { continue };
            flagged += usize::from(a.forecast);
            if a.forecast != is_forecast_line(a.text) {
                wrong.push(format!("{}: the ability \"{}\" has forecast {}", card.name, a.text, a.forecast));
            }
            if a.forecast && !(matches!(a.from, ZoneKind::Hand) && a.once_each_turn && a.condition.is_some()) {
                wrong.push(format!("{}: a forecast ability without its zone, its limit or its upkeep", card.name));
            }
        }
        if flagged != lines {
            wrong.push(format!("{}: {lines} forecast lines in its Oracle text, {flagged} forecast abilities in its file", card.name));
        }
    }
    assert!(said > 0, "no Oracle text read as a forecast ability");
    assert!(wrong.is_empty(), "forecast declared otherwise than the Oracle text says:\n{}", wrong.join("\n"));
}

#[test]
fn a_forecast_line_is_read_as_one() {
    for (line, is) in [
        ("Forecast \u{2014} {2}{U}, Reveal this card from your hand: Each player draws a card.", true),
        ("Forecast \u{2014} Tap two untapped white and/or blue creatures you control, Reveal this card from your hand: Draw a card.", true),
        ("Boast \u{2014} {1}{R}: This creature deals 1 damage to any target.", false),
        ("Whenever you activate a forecast ability, draw a card.", false),
    ] {
        assert_eq!(is_forecast_line(line), is, "{line}");
    }
}
