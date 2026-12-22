use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prevention::all_to_target_this_turn),
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent all damage that would be dealt to target creature this turn.",
    )],
    ..oracle::INDESTRUCTIBLE_AURA
};
