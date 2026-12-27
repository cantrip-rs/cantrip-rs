use cantrip_api::*;
use cantrip_mechanics::{copy, lands, targets};
use cantrip_oracle as oracle;

fn exile_and_copy_as_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::exile_first_target_creature_card_and_create_token_copy_except_its_a(g, item, Subtype::Zombie, ColorSet::of(Color::Black), 4, 4)
}

/// Two mana abilities and one that exiles a creature card with mana value X, chosen after X is (CR 601.2b-c). The token is a Zombie instead of
/// the card's other creature types and black instead of its other colors, and 4/4 (CR 707.9b, 707.9d). The Desert sacrificed may be the
/// Quarry itself, which is then not there as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP.and(sacrifice(1, targets::filters::creature)), add_any_color(1), "{T}, Sacrifice a creature: Add one mana of any color."),
        ability(
            cost("{X}{2}, {T}").and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Desert) }>)),
            exile_and_copy_as_a_zombie,
            "{X}{2}, {T}, Sacrifice a Desert: Exile target creature card with mana value X from your graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD_WITH_MANA_VALUE_X])
        .targets_after_x()
        .sorcery_speed(),
    ],
    ..oracle::LAZOTEP_QUARRY
};
