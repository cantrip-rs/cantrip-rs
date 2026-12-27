use cantrip_api::*;
use cantrip_mechanics::{effects, outlaw, triggers};
use cantrip_oracle as oracle;

const WAKE: Question = Question::new("AnimateTreasures", "have your Treasures become 3/3 Construct Assassin artifact creatures until end of turn?", "In addition to their other types", "Wake them", "Don't");

fn have_vigilance_and_haste(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Haste);
}

/// "You may have Treasures you control become 3/3 Construct Assassin artifact creatures in addition to their other types until end of
/// turn" (CR 611.2c, 205.1b, 613.1d, 613.4b): the Treasures you control as this resolves, no later one. They keep their abilities; their
/// power and toughness are set, counters and later changes applying on top (the rulings).
fn may_wake_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&WAKE))? {
        return Ok(());
    }
    let words = g.words(item.object);
    let treasures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).has_subtype(words.subtype(Subtype::Treasure))).collect();
    instruction(g, |g| {
        for treasure in treasures {
            for change in [
                EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])),
                EffectKind::AddSubtype(words.subtype(Subtype::Construct)),
                EffectKind::AddSubtype(words.subtype(Subtype::Assassin)),
                EffectKind::SetPt(3, 3),
            ] {
                g.add_effect(item.object, treasure, change, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        may_wake_treasures,
        "At the beginning of combat on your turn, you may have Treasures you control become 3/3 Construct Assassin artifact creatures in addition to their other types until end of turn.",
    )],
    statics: &[static_ability(Layer::Ability, outlaw::other_outlaws_you_control, have_vigilance_and_haste, "Other outlaws you control have vigilance and haste.")],
    ..oracle::VIHAAN_GOLDWAKER
};
