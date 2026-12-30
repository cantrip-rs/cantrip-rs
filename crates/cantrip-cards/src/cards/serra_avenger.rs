use cantrip_api::*;
use cantrip_mechanics::history::from_the_future;
use cantrip_oracle as oracle;

/// "You can't cast Serra Avenger during your first, second, or third turns of the game" (CR 601.3): its caster's own turns, an
/// extra turn counting as one. Flying and vigilance are core keywords.
pub static CARD: CardDef = CardDef { cast_only_if: Some(from_the_future), ..oracle::SERRA_AVENGER };
