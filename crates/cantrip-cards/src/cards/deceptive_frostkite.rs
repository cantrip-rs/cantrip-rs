use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of a creature you control with power 4 or greater, except it's a Dragon in addition to its
/// other types and it has flying" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d). The power is what the creature has now,
/// though the copy has only its copiable values.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    let eligible = |c: &Chars| c.is(CardType::Creature) && c.power.is_some_and(|power| power >= 4);
    let exception = |q: &dyn Query, copy: Copiable| copy.with_subtype(q.words(entering).subtype(Subtype::Dragon)).with_keyword(Keyword::Flying);
    copy::enter_as_copy_of_one_you_control(g, entry, eligible, exception, CopyAlso::NONE)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::DECEPTIVE_FROSTKITE };
