use cantrip_api::*;
use cantrip_mechanics::{epic, library, select, targets};
use cantrip_oracle as oracle;

const PERMANENT_CARD: Selection = Selection::of(select::up_to(1), &[select::ARTIFACT_CREATURE_ENCHANTMENT_OR_LAND]).called("artifact, creature, enchantment, or land");

/// "Search target opponent's library for an artifact, creature, enchantment, or land card. Put that card onto the battlefield under
/// your control. Then that player shuffles." (CR 701.23a, 701.23b.) Then epic (CR 702.50a).
fn take_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::take_from_target_players_library_onto_battlefield(g, item, PERMANENT_CARD)?;
    epic::epic(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], take_a_card), delayed: &[epic::TRIGGER], ..oracle::ETERNAL_DOMINION };
