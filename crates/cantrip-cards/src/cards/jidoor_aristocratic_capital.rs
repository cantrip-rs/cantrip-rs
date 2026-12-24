use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The Adventure (CR 716): Target opponent mills half their library, rounded down (`effects::target_player_mills_half_rounded_down`).
pub static OVERTURE: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effects::target_player_mills_half_rounded_down), ..oracle::OVERTURE };

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    adventure: Some(&OVERTURE),
    ..oracle::JIDOOR_ARISTOCRATIC_CAPITAL
};

pub static EXTRA: &[&CardDef] = &[&OVERTURE];
