use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of an artifact or creature you control, except it's an artifact creature in addition
/// to its other types, and its power and toughness are equal to this creature's power and toughness." A choice (CR 614.1c, 707.2,
/// 707.9). The exception keeps the entering creature's own power and toughness, read as it enters (so a prototyped cast keeps its
/// prototype values), and the copy is an artifact as well.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let me = entry.object;
    copy::enter_as_copy_of_one_you_control(
        g,
        entry,
        |c| c.is(CardType::Artifact) || c.is(CardType::Creature),
        move |q, values| {
            let chars = q.chars(me);
            values
                .with_type(CardType::Artifact)
                .with_type(CardType::Creature)
                .sized(chars.power.unwrap_or(0), chars.toughness.unwrap_or(0))
        },
        CopyAlso::NONE,
    )
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    ..oracle::HULKING_METAMORPH
};
