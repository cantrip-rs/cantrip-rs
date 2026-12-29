use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "{4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this turn" (CR 615.1, 609.7a): as Pay No Heed's effect, on a
/// land with its own mana ability.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}{W}{U}").and(TAP),
            prevention::all_damage_from_chosen_source_this_turn,
            "{4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this turn.",
        ),
    ],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE.text("Prevent all damage a source of your choice would deal this turn.")],
    ..oracle::PRAHV_SPIRES_OF_ORDER
};
