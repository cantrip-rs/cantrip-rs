use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may discard a card. If you do, untap this artifact." (CR 503.1a, 701.9a): the card is
/// chosen as the ability resolves, so an empty hand is asked nothing and the artifact stays tapped.
fn may_discard_a_card_to_untap_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        effects::untap_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[
        triggered(YOUR_UPKEEP, may_discard_a_card_to_untap_this, "At the beginning of your upkeep, you may discard a card. If you do, untap this artifact."),
        ability(cost("{4}").and(TAP), effects::damage_first_target::<2>, "{4}, {T}: This artifact deals 2 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::ELABORATE_FIRECANNON
};
