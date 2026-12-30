use cantrip_api::*;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Untap target Griffin. If it's a creature, it gets +1/+1 until end of turn." (CR 701.26b, 608.2h): whether it is a creature
/// is asked as this resolves, not as the ability went on the stack.
fn untap_target_griffin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(griffin) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(griffin);
    g.end_sentence();
    if g.chars(griffin).is(CardType::Creature) {
        cantrip_mechanics::pump(g, item.object, griffin, 1, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, untap_target_griffin, "{T}: Untap target Griffin. If it's a creature, it gets +1/+1 until end of turn.")
            .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Griffin) }>)]),
    ],
    ..oracle::GRIFFIN_CANYON
};
