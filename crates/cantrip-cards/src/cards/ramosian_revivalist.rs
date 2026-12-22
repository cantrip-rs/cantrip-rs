use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Rebel permanent card with mana value 5 or less from your graveyard" (CR 115.1, 202.3, 205.3, 110.4a): a permanent card in the
/// asker's own graveyard with the Rebel subtype and mana value at most 5 (an {X} cost reads X as 0 in a graveyard, CR 202.3e). The
/// card-type part is `targets::PERMANENT_CARD_TYPES`, the Rebel word is read through the Revivalist's words (CR 612.2). Ramosian Revivalist prints it.
fn rebel_permanent_card_with_mana_value_5_or_less_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard_with_mana_value_at_most(q, asker, t, &targets::PERMANENT_CARD_TYPES, 5)
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Rebel)))
}

const REBEL_PERMANENT_CARD_WITH_MANA_VALUE_5_OR_LESS_IN_YOUR_GRAVEYARD: TargetSpec =
    target(rebel_permanent_card_with_mana_value_5_or_less_in_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{6}, {T}"),
        effects::return_first_target_to_battlefield,
        "{6}, {T}: Return target Rebel permanent card with mana value 5 or less from your graveyard to the battlefield.",
    )
    .targets(&[REBEL_PERMANENT_CARD_WITH_MANA_VALUE_5_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::RAMOSIAN_REVIVALIST
};
