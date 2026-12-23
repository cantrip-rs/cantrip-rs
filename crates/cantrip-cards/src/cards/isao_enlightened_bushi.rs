use cantrip_api::*;
use cantrip_mechanics::{bushido, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target Samurai" (CR 115.1, 612.2): a Samurai as this card's words name it.
fn samurai(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Samurai])
}

/// "This spell can't be countered" (CR 101.2) is a core keyword from the content file.
pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)"),
        ability(cost("{2}"), regenerate::target_effect, "{2}: Regenerate target Samurai.").targets(&[target(samurai)]),
    ],
    ..oracle::ISAO_ENLIGHTENED_BUSHI
};
