use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target attacking Wolf or Werewolf" (CR 508.1, 205.3m, 612.2): anyone's, attacking as it is chosen and as the ability
/// resolves, both types words of this card's text.
fn attacking_wolf_or_werewolf(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::is_wolf_or_werewolf(q, asker.source, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}"),
        effects::target_creature_gains_indestructible,
        "{3}{G}: Target attacking Wolf or Werewolf gains indestructible until end of turn.",
    )
    .targets(&[target(attacking_wolf_or_werewolf)])],
    ..oracle::ULRICHS_KINDRED
};
