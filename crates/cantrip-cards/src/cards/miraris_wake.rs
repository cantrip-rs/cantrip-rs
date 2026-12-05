use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_mechanics::statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE;
use cantrip_oracle as oracle;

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

/// "Creatures you control get +1/+1." A static ability (CR 604.1) modifying power and toughness in layer 7c (CR 613.4c).
/// "Whenever you tap a land for mana, add one mana of any type that land produced." A triggered mana ability (CR 605.1b):
/// no target, triggered by a mana ability, it could add mana - so it resolves at once, off the stack (CR 605.4a). One type
/// of those the land produced, chosen when there were two or more, with none of the land's restrictions or riders (its
/// rulings; CR 106.1b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, you_tap_a_land_for_mana),
        mana::add_one_mana_of_any_type_that_land_produced,
        "Whenever you tap a land for mana, add one mana of any type that land produced.",
    )
    .mana_ability(TriggeredMana::OneOfProduced)],
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    ..oracle::MIRARIS_WAKE
};
