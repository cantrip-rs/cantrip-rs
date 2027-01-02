use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have 5 or less life": the intervening "if", asked as the ability triggers and again as it resolves (CR 603.4).
fn you_have_five_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life <= 5
}

/// Temple of Aclazotz. "Transforms from" is reminder text. The last ability reads the sacrificed creature's toughness as it
/// last existed (CR 608.2h, the ruling).
pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(
            TAP.and(sacrifice(1, filters::creature)),
            effects::gain_life_equal_sacrificed_creatures_toughness,
            "{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.",
        ),
    ],
    ..oracle::TEMPLE_OF_ACLAZOTZ
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}").and(life(2)), |g, item| effects::draw(g, item, 1), "{1}{B}, Pay 2 life: Draw a card."),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_transform_this,
            "At the beginning of your upkeep, if you have 5 or less life, you may transform Arguel's Blood Fast.",
        )
        .condition(you_have_five_or_less_life),
    ],
    back: Some(&BACK),
    ..oracle::ARGUELS_BLOOD_FAST
};
