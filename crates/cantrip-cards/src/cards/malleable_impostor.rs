use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of a creature an opponent controls, except it's a Faerie Shapeshifter in addition to its
/// other types and it has flying" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    copy::enter_as_copy_of_creature_an_opponent_controls(g, entry, |q, copy| {
        let words = q.words(entering);
        copy.with_subtype(words.subtype(Subtype::Faerie)).with_subtype(words.subtype(Subtype::Shapeshifter)).with_keyword(Keyword::Flying)
    })
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::MALLEABLE_IMPOSTOR };
