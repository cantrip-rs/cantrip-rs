use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power equal to its toughness enters" (CR 603.6a): the entering creature's power and
/// toughness as it entered are compared. A creature with no power or no toughness does not match.
fn creature_with_equal_power_and_toughness_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    let chars = q.chars(creature);
    (chars.power.is_some() && chars.power == chars.toughness).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_with_equal_power_and_toughness_enters),
        |g, item| effects::may_pay_to_draw(g, item, cost("{1}")),
        "Whenever a creature you control with power equal to its toughness enters, you may pay {1}. If you do, draw a card.",
    )],
    ..oracle::SYMMETRY_MATRIX
};
