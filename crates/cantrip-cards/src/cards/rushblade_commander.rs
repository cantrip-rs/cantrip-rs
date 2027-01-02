use cantrip_api::*;
use cantrip_mechanics::{lands::sub, statics};
use cantrip_oracle as oracle;

/// "Warriors your team controls have haste." (CR 702.10, 205.3m, 613.1f): the engine plays no games between teams, so "your team"
/// is "you" (CR 102.3, 810.1). Every permanent with the Warrior type, read through the words of this card's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_of_subtype::<{ sub(Subtype::Warrior) }>, statics::have_haste, "Warriors your team controls have haste.")],
    ..oracle::RUSHBLADE_COMMANDER
};
