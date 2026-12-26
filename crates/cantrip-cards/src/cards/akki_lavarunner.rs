use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, triggers};
use cantrip_oracle as oracle;

/// "If a red source would deal damage to a player, it deals that much damage plus 1 to that player instead" (CR 614.1, 120.3):
/// damage above zero, dealt to a player by a source that is red as it deals it (CR 609.7), combat or not, whoever controls the source.
fn red_source_deals_damage_to_a_player(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    d.amount > 0
        && matches!(d.target, Target::Player(_))
        && q.damage_source_chars(d.source).colors.has(q.words(asker.source).color(Color::Red))
}

/// Tok-Tok, Volcano Born, the flipped half (CR 710.1b): protection from red (CR 702.16a), and the red damage replacement above.
pub static FLIPPED: CardDef = CardDef {
    protection: ColorSet::of(Color::Red),
    replacements: &[replacement(
        ReplacementKind::Damage,
        red_source_deals_damage_to_a_player,
        replacements::plus::<1>,
        "If a red source would deal damage to a player, it deals that much damage plus 1 to that player instead.",
    )],
    ..oracle::TOK_TOK_VOLCANO_BORN
};

/// "Whenever this creature deals damage to an opponent, flip it" (CR 603.2, 120.2): one trigger for each source of damage event.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        effects::flip_self,
        "Whenever this creature deals damage to an opponent, flip it.",
    )],
    flip: Some(&FLIPPED),
    ..oracle::AKKI_LAVARUNNER
};
