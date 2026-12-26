use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's a Synth artifact creature in addition to its
/// other types" (CR 614.1c, 707.2, 707.9b): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| {
        copy.with_type(CardType::Artifact).with_type(CardType::Creature).with_subtype(q.words(entering).subtype(Subtype::Synth))
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::SYNTH_INFILTRATOR };
