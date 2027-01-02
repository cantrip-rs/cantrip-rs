use cantrip_api::*;
use cantrip_mechanics::{choose, cost_reduction};
use cantrip_oracle as oracle;

/// The five card types Cloud Key offers, words of its text.
const TYPES: &[&str] = &["Artifact", "Creature", "Enchantment", "Instant", "Sorcery"];

/// "As this artifact enters, choose artifact, creature, enchantment, instant, or sorcery." (CR 614.12a, 607.2d): asked of its
/// controller however it enters, and kept on the permanent as its chosen option. A copy makes its own choice (CR 707.6).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..TYPES.len() as u8)
}

/// "Spells you cast of the chosen type cost {1} less to cast." (CR 601.2f, 118.7a; ruling 2021-03-19)
fn chosen_type_spells_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast_of_chosen_card_type(q, &CARD, source, player, costed, 1)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: TYPES,
    cost_changes: &[chosen_type_spells_cost_less],
    ..oracle::CLOUD_KEY
};
