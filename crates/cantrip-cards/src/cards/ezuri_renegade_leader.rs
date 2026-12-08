use cantrip_api::*;
use cantrip_mechanics::{pump, regenerate, targets};
use cantrip_oracle as oracle;

/// "another target Elf" (CR 115.1, 205.3m): a permanent on the battlefield, any controller's, that is an Elf as the layers made it
/// (Elf read through the words of this card's text, CR 612), other than this creature.
fn another_elf(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Elf])
}

/// "{G}: Regenerate another target Elf." (CR 701.19a): the shield goes to the target if it is still a legal target.
fn regenerate_another_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target(g, item, 0);
    Ok(())
}

/// "{2}{G}{G}{G}: Elf creatures you control get +3/+3 and gain trample until end of turn." (CR 611.2c, 205.3m): the Elf creatures
/// its controller controls as it resolves, this creature among them; a creature that becomes an Elf or enters later gets nothing.
/// Elf is read through the words of this card's text (CR 612).
fn elves_get_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(elf)).collect();
    instruction(g, |g| {
        for id in elves {
            pump(g, item.object, id, 3, 3);
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), regenerate_another_elf, "{G}: Regenerate another target Elf.").targets(&[target(another_elf)]),
        ability(cost("{2}{G}{G}{G}"), elves_get_and_gain, "{2}{G}{G}{G}: Elf creatures you control get +3/+3 and gain trample until end of turn."),
    ],
    ..oracle::EZURI_RENEGADE_LEADER
};
