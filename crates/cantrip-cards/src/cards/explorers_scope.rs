use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::library;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_ATTACKS;
use cantrip_oracle as oracle;

/// The shared look helper takes a tapped flag and returns the card it looked at; the trigger wants only success, so the result is
/// dropped. A declined or nonland card stays on top of the library.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_ATTACKS,
            |g, item| library::look_at_top_may_put_land_onto_battlefield(g, item, true).map(|_| ()),
            "Whenever equipped creature attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::EXPLORERS_SCOPE
};
