use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "Agent Frank Horrigan has indestructible as long as it attacked this turn" (CR 611.3a, 508.1): only itself, and only while
/// it was declared as an attacker this turn. One put onto the battlefield attacking was never declared (CR 508.4); once
/// declared it stays so for the turn, whatever happens to it in combat (the rulings).
fn itself_if_it_attacked_this_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && view.history().attacked_this_turn(source)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_if_it_attacked_this_turn,
        statics::have_indestructible,
        "Agent Frank Horrigan has indestructible as long as it attacked this turn.",
    )],
    abilities: &[triggered(THIS_ENTERS_OR_ATTACKS, effects::proliferate_twice, "Whenever Agent Frank Horrigan enters or attacks, proliferate twice.")],
    ..oracle::AGENT_FRANK_HORRIGAN
};
