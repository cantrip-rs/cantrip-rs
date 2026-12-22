//! A card with suspend gives its number and its cost twice: `CardDef::suspend` (what the card is) and the special action it lists
//! among its abilities (what a player pays, `cantrip_mechanics::suspend::ability` and `x_ability`). This test holds both to the
//! line "Suspend N-[cost]" (CR 702.62a) of the card's Oracle text (`CardDef::text`, generated from its JSON).

use cantrip_api::*;

/// The number and the cost of a line "Suspend N-[cost]", its X as 0; nothing for any other line.
fn printed(line: &str) -> Option<(u8, &str)> {
    let (count, rest) = line.strip_prefix("Suspend ")?.split_once('\u{2014}')?;
    let end = rest.rfind('}').map(|_| rest.find(|c: char| c == ' ' || c == '.').unwrap_or(rest.len()))?;
    Some((if count == "X" { 0 } else { count.parse().ok()? }, &rest[..end]))
}

#[test]
fn suspend_is_declared_and_paid_as_the_oracle_text_says() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    let mut read = 0;
    for card in table.cards.iter() {
        let said = card.text.lines().find_map(printed);
        let (count, cost) = match (said, card.suspend) {
            (None, None) => continue,
            (Some((count, cost)), Some(def)) if def.count == count && def.cost == mana(cost) => (count, cost),
            _ => {
                wrong.push(format!("{}: the text says {said:?}, CardDef::suspend another thing", card.name));
                continue;
            }
        };
        read += 1;
        let actions: Vec<&ActivatedDef> = card.abilities.iter().filter_map(|a| if let AbilityDef::Activated(a) = a { Some(a) } else { None }).filter(|a| a.timing == Timing::AsCast).collect();
        let [action] = actions[..] else {
            wrong.push(format!("{}: {} suspend actions among its abilities, not one", card.name, actions.len()));
            continue;
        };
        if action.cost.mana != mana(cost) || printed(action.text) != Some((count, cost)) {
            wrong.push(format!("{}: the text says {said:?}, the action costs {} and reads \"{}\"", card.name, action.cost.mana, action.text));
        }
    }
    assert!(read > 0, "no Oracle text read as printing suspend");
    assert!(wrong.is_empty(), "suspend declared otherwise than the Oracle text says:\n{}", wrong.join("\n"));
}

#[test]
fn a_suspend_line_is_read_as_its_number_and_its_cost() {
    for (line, reads) in [
        ("Suspend 3\u{2014}{0} (Rather than cast this card from your hand, ...)", Some((3, "{0}"))),
        ("Suspend 10\u{2014}{R}", Some((10, "{R}"))),
        ("Suspend X\u{2014}{X}{3}{U}. X can't be 0. (Rather than ...)", Some((0, "{X}{3}{U}"))),
        ("If it doesn't have suspend, it gains suspend.", None),
        ("Flying", None),
    ] {
        assert_eq!(printed(line), reads, "{line}");
    }
}
