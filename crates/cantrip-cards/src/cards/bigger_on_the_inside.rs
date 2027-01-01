use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, choose_color_for, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "{T}: Target player adds two mana of any one color. The next spell they cast this turn has cascade." (CR 106.4, 602.1,
/// 611.2f): it has a target, so it is no mana ability (CR 605.1a). That player chooses the color. The next spell they cast this
/// turn gains cascade as it is put on the stack, which triggers on that spell (CR 702.85a).
fn add_mana_and_grant_cascade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let color = choose_color_for(g, player, item.object, ColorUse::AddMana)?;
    g.add_mana(player, color.mana(), 2);
    g.end_sentence();
    let next = EffectKind::SpellGain { card: item.ability.card, index: 0, player, words: g.words(item.object) };
    g.add_player_effect(item.controller, item.object, next, Duration::EndOfTurn);
    Ok(())
}

fn any_spell(_: &dyn Query, _: &Asker, _: ObjectId, _: PlayerId) -> bool {
    true
}

const GRANTED: &str = "{T}: Target player adds two mana of any one color. The next spell they cast this turn has cascade.";

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT_OR_LAND),
    delayed: &[ability(cost("{T}"), add_mana_and_grant_cascade, GRANTED).targets(&[targets::PLAYER]), triggers::CASCADE],
    lasting_spell_gains: &[LastingSpellGain {
        text: "The next spell you cast this turn has cascade.",
        gain: SpellGain { gains: any_spell, ability: 1 },
        next: true,
    }],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted permanent has \"{T}: Target player adds two mana of any one color. The next spell they cast this turn has cascade.\"",
    )],
    ..oracle::BIGGER_ON_THE_INSIDE
};
