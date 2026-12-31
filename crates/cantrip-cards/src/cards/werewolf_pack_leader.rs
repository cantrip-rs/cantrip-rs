use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, this creature has base power and toughness 5/3, gains trample, and is a Werewolf" (CR 205.1a, 613.1d,
/// 613.4b): one instruction. It says no "in addition", so Werewolf replaces its creature types.
fn take_wolf_form(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let werewolf = g.words(item.object).subtype(Subtype::Werewolf);
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::SetCreatureType(werewolf), Duration::EndOfTurn);
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Trample);
        g.add_effect(item.object, item.object, EffectKind::SetPt(5, 3), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::this_attacks_having_attacked_with_total_power_six),
            effects::draw_a_card,
            "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, draw a card.",
        ),
        ability(cost("{3}{G}"), take_wolf_form, "{3}{G}: Until end of turn, this creature has base power and toughness 5/3, gains trample, and is a Werewolf."),
    ],
    ..oracle::WEREWOLF_PACK_LEADER
};
