use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "If you control a Vraska planeswalker" (CR 603.4): a planeswalker of the Vraska subtype controlled by the ability's controller,
/// so an opponent's Vraska does not count. As an intervening "if" it is asked as the ability would trigger and again as it resolves.
fn you_control_a_vraska(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Vraska)
    })
}

/// "When this creature dies, if you control a Vraska planeswalker, you gain life equal to this creature's power." The power is
/// last known (CR 608.2h, 700.4), read through `effects::gain_life_equal_to_its_power`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        effects::gain_life_equal_to_its_power,
        "When this creature dies, if you control a Vraska planeswalker, you gain life equal to this creature's power.",
    )
    .condition(you_control_a_vraska)],
    ..oracle::ATTENDANT_OF_VRASKA
};
