use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::mana;
use cantrip_mechanics::triggers::CREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

/// "Whenever you tap a land for mana, add one mana of any type that land produced." A triggered mana ability (CR 605.1b), so
/// it resolves at once, off the stack (CR 605.4a): one type of those the land produced, chosen when there were two or more,
/// with none of the land's restrictions or riders (its rulings; CR 106.1b).
///
/// "Whenever you tap a land for mana" (CR 106.12, 106.12a, 605.1b): a land tapped for mana by this ability's controller,
/// whoever controls the land, handed to `mana::that_land_produced` for the types of mana its ability produced - nothing
/// produced triggers nothing.
fn you_tap_a_land_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (land, player, produced) = mana::land_tapped_for_mana(q, event)?;
    if player != q.controller(source) {
        return None;
    }
    mana::that_land_produced(land, player, produced)
}

/// "Whenever you cast a creature spell, draw a card."
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
        when(EventMask::TAPPED, you_tap_a_land_for_mana),
        mana::add_one_mana_of_any_type_that_land_produced,
        "Whenever you tap a land for mana, add one mana of any type that land produced. (The types of mana are white, blue, black, red, green, and colorless.)",
    )
    .mana_ability(TriggeredMana::OneOfProduced),
        triggered(CREATURE_SPELL_YOU_CAST, draw_a_card, "Whenever you cast a creature spell, draw a card."),
    ],
    ..oracle::ZENDIKAR_RESURGENT
};
