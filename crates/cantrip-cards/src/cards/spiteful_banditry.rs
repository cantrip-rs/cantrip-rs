use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, it deals X damage to each creature." (CR 603.2, 120.3): the X paid for the spell, read from the
/// permanent it became (CR 107.3a).
fn deal_x_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    effects::damage_each_creature(g, item, u32::from(x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, deal_x_to_each_creature, "When this enchantment enters, it deals X damage to each creature."),
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            tokens::create_a_treasure,
            "Whenever one or more creatures your opponents control die, you create a Treasure token. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
    ],
    ..oracle::SPITEFUL_BANDITRY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
