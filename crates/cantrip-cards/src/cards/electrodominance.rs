use cantrip_api::*;
use cantrip_mechanics::{choose, damage_target, targets};
use cantrip_oracle as oracle;

/// "Electrodominance deals X damage to any target. You may cast a spell with mana value X or less from your hand without
/// paying its mana cost." (CR 107.3, 608.2g, 118.9): the damage first, then the spell, cast while this is resolving, so a
/// creature dealt lethal damage is still there. The spell's mana value is judged as cast, X in it being 0.
fn dominate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x;
    damage_target(g, item, 0, x);
    g.end_sentence();
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", move |_, _, way| u32::from(way.mana_value) <= x)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], dominate), ..oracle::ELECTRODOMINANCE };
