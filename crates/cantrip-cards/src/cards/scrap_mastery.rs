use cantrip_api::*;
use cantrip_mechanics::graveyards;
use cantrip_oracle as oracle;

/// "Each player exiles all artifact cards from their graveyard, then sacrifices all artifacts they control, then puts all cards
/// they exiled this way onto the battlefield."
fn effect(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    graveyards::each_player_exchanges_graveyard_and_battlefield(g, CardType::Artifact)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SCRAP_MASTERY };
