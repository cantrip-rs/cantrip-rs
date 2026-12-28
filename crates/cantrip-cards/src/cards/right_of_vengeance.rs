use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens, triggers};
use cantrip_oracle as oracle;

/// "Destroy that creature and create a 2/1 red Klingon Warrior creature token with haste" (CR 701.8a, 701.7): the
/// creature that dealt the damage is the trigger's subject; the token is made even if that creature is gone.
fn destroy_and_create(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.destroy(creature);
    }
    tokens::create(g, item.controller, &tokens::KLINGON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(
        triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
        destroy_and_create,
        "Whenever a creature deals combat damage to you, destroy that creature and create a 2/1 red Klingon Warrior creature token with haste.",
    )],
    ..oracle::RIGHT_OF_VENGEANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KLINGON];
