use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a Treasure token and venture into the dungeon" (CR 111.10a, 701.49).
fn steal_its_eyes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_treasure(g, item)?;
    effects::venture_into_the_dungeon(g, item)
}

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Smash It \u{2014} Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Lift the Curse \u{2014} Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(steal_its_eyes, "Steal Its Eyes \u{2014} Create a Treasure token and venture into the dungeon."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::YOU_FIND_A_CURSED_IDOL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
