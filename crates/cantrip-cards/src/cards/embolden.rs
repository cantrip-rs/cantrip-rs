use cantrip_api::*;
use cantrip_mechanics::{flashback, prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 4 damage that would be dealt this turn to any number of targets, divided as you choose." (CR 615.7, 601.2d):
/// its shares are announced as it is cast, and each target still legal gets a shield of its share.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], prevention::shield_each_target_its_share),
    divide: Some(Divide { total: 4, reads: None }),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 4 damage that would be dealt this turn to any number of targets, divided as you choose.")],
    ways: &[flashback::way(cost("{1}{W}"), "Flashback {1}{W}")],
    ..oracle::EMBOLDEN
};
