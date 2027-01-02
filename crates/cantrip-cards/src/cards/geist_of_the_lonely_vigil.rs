use cantrip_api::*;
use cantrip_mechanics::delirium;
use cantrip_oracle as oracle;

/// "Delirium \u{2014} This creature can attack as though it didn't have defender as long as there are four or more card types
/// among cards in your graveyard" (CR 702.3b, 609.4): only itself, whatever it attacks, and judged each time it is asked.
fn itself_attacks_despite_defender_with_delirium(q: &dyn Query, asker: &Asker, creature: ObjectId, _: Target) -> bool {
    creature == asker.source && delirium(q, asker.controller)
}

pub static CARD: CardDef = CardDef {
    attacks_despite_defender: &[itself_attacks_despite_defender_with_delirium],
    ..oracle::GEIST_OF_THE_LONELY_VIGIL
};
