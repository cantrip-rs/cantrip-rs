use super::gelatinous_genesis::OOZE_X_X_GREEN;
use cantrip_api::*;
use cantrip_mechanics::{delirium, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy up to one target artifact, up to one target creature, and up to one target enchantment. Delirium \u{2014} Then if
/// there are four or more card types among cards in your graveyard, create an X/X green Ooze creature token, where X is the
/// total mana value of permanents destroyed this way." (CR 701.8a, 202.3, 608.2c). One permanent chosen for two of the targets is
/// destroyed, and counted, once. Each mana value is read before the destruction (CR 608.2h), and only the permanents that were
/// destroyed count, not an indestructible one. Delirium is judged after the destruction ("Then"), so your own permanents destroyed
/// here are in the graveyard by then (the ruling).
fn destroy_then_make_an_ooze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut chosen = targets::legal_objects(g, item);
    chosen.sort_unstable();
    chosen.dedup();
    let mana_values: Vec<(ObjectId, i32)> = chosen.iter().map(|&id| (id, g.mana_value(id) as i32)).collect();
    let destroyed = g.destroy_all(&chosen);
    g.end_sentence();
    if delirium(g, item.controller) {
        let x = mana_values.iter().filter(|(id, _)| destroyed.permanents().contains(id)).map(|&(_, mana_value)| mana_value).sum();
        tokens::create_sized(g, item.object, item.controller, &OOZE_X_X_GREEN, (x, x), 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.optional(), targets::CREATURE.optional(), targets::ENCHANTMENT.optional()], destroy_then_make_an_ooze),
    ..oracle::CONVERT_TO_SLIME
};

pub static EXTRA: &[&CardDef] = &[&OOZE_X_X_GREEN];
