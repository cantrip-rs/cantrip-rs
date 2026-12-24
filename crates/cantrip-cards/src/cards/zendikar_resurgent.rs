use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::mana;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell, draw a card."
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        when(EventMask::TAPPED, mana::you_tap_a_land_for_its_produced_types),
        mana::add_one_mana_of_any_type_that_land_produced,
        "Whenever you tap a land for mana, add one mana of any type that land produced. (The types of mana are white, blue, black, red, green, and colorless.)",
    )
    .mana_ability(TriggeredMana::OneOfProduced),
        triggered(CREATURE_SPELL_YOU_CAST, draw_a_card, "Whenever you cast a creature spell, draw a card."),
    ],
    ..oracle::ZENDIKAR_RESURGENT
};
