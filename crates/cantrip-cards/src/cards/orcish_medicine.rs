use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gains your choice of lifelink or indestructible until end of turn. Amass Orcs 1." (CR 608.2d, 611.2a, 701.47a):
/// the keyword is chosen as the spell resolves. With its only target illegal the spell doesn't resolve, so nothing is amassed
/// (CR 608.2b).
fn keyword_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, creature, &[Keyword::Lifelink, Keyword::Indestructible])?;
    amass_orcs::<1>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], keyword_then_amass),
    labels: &["Lifelink", "Indestructible"],
    ..oracle::ORCISH_MEDICINE
};
