use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Cast this spell only if you control two or more Vampires." (CR 601.3): a restriction on casting, checked before the spell
/// is put on the stack. Vampires are counted from the battlefield, not as the spell resolves.
fn you_control_two_or_more_vampires(q: &dyn Query, asker: &Asker) -> bool {
    let vampire = q.words(asker.source).subtype(Subtype::Vampire);
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).has_subtype(vampire)).count() >= 2
}

/// "Destroy target creature. You gain 4 life." (CR 701.8, 119.3): the life is gained whether or not the creature was destroyed
/// (an indestructible one stays), as long as the spell resolved; if its only target is gone it does not resolve (CR 608.2b)
/// and no life is gained.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::destroy_first_target_and_gain_life::<4>),
    cast_only_if: Some(you_control_two_or_more_vampires),
    ..oracle::FEAST_OF_BLOOD
};
