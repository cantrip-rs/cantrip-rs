use cantrip_api::*;
use cantrip_mechanics::{effects, rad, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target artifact. Create four Treasure tokens." With the target illegal the whole spell does nothing (CR 608.2b); an
/// indestructible artifact stays, and the Treasures are made all the same.
fn disarm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 4, false)?;
    Ok(())
}

/// "Megaton's Fate deals 8 damage to each creature. Each player gets four rad counters." (CR 729.1)
fn detonate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 8);
    rad::each_player_gets(g, 4);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(disarm, "Disarm \u{2014} Destroy target artifact. Create four Treasure tokens.").targets(&[targets::ARTIFACT]),
    mode(detonate, "Detonate \u{2014} Megaton's Fate deals 8 damage to each creature. Each player gets four rad counters."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::MEGATONS_FATE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
