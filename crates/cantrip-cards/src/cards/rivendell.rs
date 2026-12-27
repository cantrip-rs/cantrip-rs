use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::lands::enters_tapped_unless_you_control_a_legendary_creature;
use cantrip_oracle as oracle;

/// "Activate only if you control a legendary creature" (CR 602.1b): asked as the ability is activated (CR 602.5), never again as it
/// resolves.
fn you_control_a_legendary_creature(q: &dyn Query, me: &Asker) -> bool {
    q.permanents_of(me.controller).into_iter().any(|id| {
        let permanent = q.chars(id);
        permanent.is(CardType::Creature) && permanent.supertypes.legendary
    })
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(cost("{1}{U}").and(TAP), effects::scry_two, "{1}{U}, {T}: Scry 2. Activate only if you control a legendary creature.")
            .condition(you_control_a_legendary_creature),
    ],
    ..oracle::RIVENDELL
};
