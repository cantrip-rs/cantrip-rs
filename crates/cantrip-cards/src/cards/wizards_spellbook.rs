use cantrip_api::*;
use cantrip_mechanics::{choose, copy, targets};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from a graveyard. Roll a d20. 1—9 | Copy that card. You may cast the copy. 10—19 | Copy that
/// card. You may cast the copy by paying {1} rather than paying its mana cost. 20 | Copy each card exiled with this artifact. You may
/// cast any number of the copies without paying their mana costs." (CR 706.3, 707.12, 607.2a, 608.2g): a copy not cast as the ability
/// resolves is never cast (CR 704.5e). The cards of the last row are those this artifact, this same object, has exiled.
fn exile_roll_and_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile_with(&[card], g.linked(item), false).first().copied();
    match (g.roll_die(you, 20).result, exiled) {
        (1..=9, Some(card)) => {
            copy::may_cast_a_copy_paying_costs(g, you, card)?;
        }
        (10..=19, Some(card)) => {
            copy::may_cast_a_copy_for(g, you, card, mana("{1}"))?;
        }
        (20, _) => {
            let copies: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter_map(|card| g.create_copy_in_exile(card, you)).collect();
            choose::cast_any_number_free(g, you, item.object, &copies)?;
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        exile_roll_and_copy,
        "{T}: Exile target instant or sorcery card from a graveyard. Roll a d20. Activate only as a sorcery.\n1\u{2014}9 | Copy that card. You may cast the copy.\n10\u{2014}19 | Copy that card. You may cast the copy by paying {1} rather than paying its mana cost.\n20 | Copy each card exiled with this artifact. You may cast any number of the copies without paying their mana costs.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_A_GRAVEYARD])
    .sorcery_speed()],
    ..oracle::WIZARDS_SPELLBOOK
};
