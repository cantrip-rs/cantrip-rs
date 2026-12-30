use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control get +2/+2 and gain vigilance and lifelink until end of turn" (CR 611.2): the creatures there are as it
/// resolves, and no creature that enters later is affected.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get_and_gain::<2, 2, { Keywords::of(&[Keyword::Vigilance, Keyword::Lifelink]).0 }>),
    ..oracle::FOR_THE_EMPEROR
};
