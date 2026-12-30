use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an artifact or enchantment is put into your graveyard from the battlefield" (CR 603.10a, 400.3): a permanent that was either as
/// it left, a token too. It goes to its owner's graveyard, so one of yours that an opponent controlled counts, and one of theirs that
/// you controlled does not.
fn artifact_or_enchantment_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_into_your_graveyard(q, me, event, |q, old| q.chars(old).is(CardType::Artifact) || q.chars(old).is(CardType::Enchantment))?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_or_enchantment_put_into_your_graveyard),
        effects::gain_life_amount::<1>,
        "Whenever an artifact or enchantment is put into your graveyard from the battlefield, you gain 1 life.",
    )],
    ..oracle::SCRAPHEAP
};
