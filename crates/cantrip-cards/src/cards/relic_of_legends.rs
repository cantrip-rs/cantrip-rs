use cantrip_api::*;
use cantrip_mechanics::untapped_creature_you_control;
use cantrip_oracle as oracle;

/// "An untapped legendary creature you control" as the permanent a cost taps (CR 118.3, 205.4a): legendary is a supertype, read
/// as the layers made it. One that came under its controller's control this turn counts: the cost is not that creature's {T}
/// (CR 302.6, and the card's ruling).
fn untapped_legendary_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).supertypes.legendary
}

/// "{T}: Add one mana of any color." and "Tap an untapped legendary creature you control: Add one mana of any color." Two mana
/// abilities (CR 605.1a); the second's cost does not tap the Relic, so it can be activated with the Relic already tapped.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        mana_ability(
            Cost::tap_untapped(1, untapped_legendary_creature_you_control),
            add_any_color(1),
            "Tap an untapped legendary creature you control: Add one mana of any color.",
        ),
    ],
    ..oracle::RELIC_OF_LEGENDS
};
