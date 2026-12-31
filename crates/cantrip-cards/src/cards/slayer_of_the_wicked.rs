use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target Vampire, Werewolf, or Zombie" (CR 115.1, 205.3m): a permanent with one of those creature types, whoever controls it.
fn vampire_werewolf_or_zombie(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Vampire, Subtype::Werewolf, Subtype::Zombie])
}

/// "When this creature enters, you may destroy target Vampire, Werewolf, or Zombie." (CR 603.6a, 701.8a): the "may" is asked as the
/// trigger resolves, and declining destroys nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_destroy_first_target,
        "When this creature enters, you may destroy target Vampire, Werewolf, or Zombie.",
    )
    .targets(&[target(vampire_werewolf_or_zombie)])],
    ..oracle::SLAYER_OF_THE_WICKED
};
