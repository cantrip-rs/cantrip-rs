use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment." (CR 602.2, 118.12): the sacrifice is a cost and
/// the target is judged again as the ability resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(cost("{2}"), add_any_color(1), "{2}: Add one mana of any color."),
        ability(cost("{6}").and(TAP).and(SACRIFICE_THIS), effects::destroy_first_target, "{6}, {T}, Sacrifice this artifact: Destroy target creature or enchantment.")
            .targets(&[target(targets::creature_or_enchantment)]),
    ],
    ..oracle::URN_OF_GODFIRE
};
