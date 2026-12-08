use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::history::a_creature_died_this_turn;
use cantrip_mechanics::lands::enters_tapped_unless_you_control_a_legendary_creature;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Amass Orcs X." (CR 701.47a, 107.3a): X is the one announced for the ability, whose cost counted it twice ({X}{X}); an X of 0
/// still amasses, creating the 0/0 Army when its controller has none.
fn amass_orcs_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, item.x as i32)
}

/// "Barad-dûr enters tapped unless you control a legendary creature." is the shared land replacement (CR 614.1d); "{T}: Add {B}."
/// is its mana ability (CR 605.1a). "Activate only if a creature died this turn" is an activation instruction (CR 602.1b), checked
/// as the ability is activated (CR 602.5), never again as it resolves.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(cost("{X}{X}{B}").and(TAP), amass_orcs_x, "{X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died this turn.").condition(a_creature_died_this_turn),
    ],
    ..oracle::BARAD_D_R
};

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
