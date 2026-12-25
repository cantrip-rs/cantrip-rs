use cantrip_api::*;
use cantrip_mechanics::effects::this_base_pt_until_end_of_turn;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

/// "Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of turn." (CR 603.2, 613.4b, 611.2a,
/// 702.33a). The kicked check reads the spell as it is cast (CR 601.2i); the setting is layer 7b, so counters and pumps still count.
fn kicked_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && kicker::spell_was_kicked(q, *spell) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, kicked_spell_you_cast),
        this_base_pt_until_end_of_turn::<5, 5>,
        "Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of turn.",
    )],
    ..oracle::RISEN_RIPTIDE
};
