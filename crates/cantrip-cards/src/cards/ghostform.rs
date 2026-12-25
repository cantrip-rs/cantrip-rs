use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Up to two target creatures can't be blocked this turn." (CR 509.1b, 611.2a, 115.1): each target still legal as the spell resolves
/// can't be blocked until end of turn, as one instruction (CR 608.2b); zero targets is allowed (CR 601.2c).
fn each_target_cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        for creature in targets::legal_objects(g, item) {
            g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], each_target_cant_be_blocked_this_turn),
    ..oracle::GHOSTFORM
};
