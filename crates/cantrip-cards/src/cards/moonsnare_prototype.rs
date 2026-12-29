use cantrip_api::*;
use cantrip_mechanics::{card_types, library, targets, untapped_you_control};
use cantrip_oracle as oracle;

/// "Another untapped artifact or creature you control" (CR 118.3): the {T} of the mana ability taps the Prototype itself, so
/// it is never the permanent tapped for the other part of the cost.
fn another_untapped_artifact_or_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && untapped_you_control::<{ card_types(&[CardType::Artifact, CardType::Creature]) }>(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP.and(Cost::tap_untapped(1, another_untapped_artifact_or_creature_you_control)),
            add_n(Mana::C, 1),
            "{T}, Tap an untapped artifact or creature you control: Add {C}.",
        ),
        ability(cost("{4}{U}").and(DISCARD_THIS), library::owner_puts_first_target_on_top_or_bottom, "Channel — {4}{U}, Discard this card: The owner of target nonland permanent puts it on their choice of the top or bottom of their library.")
            .targets(&[targets::NONLAND_PERMANENT])
            .from(ZoneKind::Hand),
    ],
    ..oracle::MOONSNARE_PROTOTYPE
};
