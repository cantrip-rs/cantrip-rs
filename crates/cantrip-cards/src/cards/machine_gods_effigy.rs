use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

const ADD_BLUE: AbilityDef = mana_ability(TAP, add(Mana::U), "{T}: Add {U}.");

/// The ability the copy's exception adds (CR 707.9a).
pub static EXCEPTION: CardDef = CardDef { name: "Machine God's Effigy (copy exception)", abilities: &[ADD_BLUE], ..CardDef::BLANK };

/// "You may have this artifact enter as a copy of any creature on the battlefield, except it's an artifact and it has '{T}: Add {U}.' (It's not
/// a creature.)" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d). It keeps the copied creature's name, supertypes, artifact
/// subtypes and abilities, and no other type (the rulings).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, values| {
        copy::an_artifact_and_nothing_else(q, values, SubtypeSet::NONE).with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 })
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), abilities: &[ADD_BLUE], ..oracle::MACHINE_GODS_EFFIGY };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
