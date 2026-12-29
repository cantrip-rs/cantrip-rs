use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 2 damage that would be dealt to target legendary creature this turn." (CR 615.7): a shield on the creature,
/// which stays on it though it stops being legendary later; one no longer legal as the ability resolves gets none (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(
            cost("{W}, {T}"),
            prevention::prevent_the_next_damage_to_first_target::<2>,
            "{W}, {T}: Prevent the next 2 damage that would be dealt to target legendary creature this turn.",
        )
        .targets(&[targets::LEGENDARY_CREATURE]),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to target legendary creature this turn.")],
    ..oracle::EIGANJO_CASTLE
};
