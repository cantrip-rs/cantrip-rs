//! Devotion (CR 700.5), a count cards read: Thassa's Oracle, Nykthos, Shrine to Nyx, Setessan Petitioner; and the Theros
//! Gods' "As long as your devotion to [color] is less than N, [this] isn't a creature" (`not_a_creature_below`).
use crate::impending::not_a_creature;
use cantrip_api::*;

/// Mana symbols of `color` in a permanent's or spell's mana cost (CR 700.5, 202.2; Namor the Sub-Mariner counts a spell's): hybrid ({U/R}, {2/U}) and Phyrexian symbols of the
/// color each count once, numeric and other colors' symbols not. A copy counts the cost it copies (CR 707.2, 700.5a),
/// none if it has none (CR 707.9b); a Room permanent counts its unlocked doors alone (CR 709.5).
pub fn symbols_of(q: &dyn Query, id: ObjectId, color: Color) -> u32 {
    q.mana_symbols(id, color)
}

/// Whether a permanent on the battlefield counts toward its controller's devotion: every one but a permanent being judged as
/// it would exist there as it enters (`GameState::judged_entering`, CR 614.12), which is not there yet - "Because
/// replacement effects are considered before the God is on the battlefield, the mana symbols in its mana cost won't be
/// counted" (the Theros Gods' ruling of 2020-01-24).
fn counted(state: &GameState, id: ObjectId) -> bool {
    state.judged_entering.get() != Some(id)
}

/// "Your devotion to [color]" (CR 700.5): the mana symbols of `color` among the mana costs of permanents `player`
/// controls, counted now.
pub fn devotion(q: &dyn Query, player: PlayerId, color: Color) -> u32 {
    devotion_to_colors(q, player, ColorSet::of(color))
}

/// How much a permanent, `card` being the definition it has now, adds to each count of its controller's devotion besides its mana cost:
/// "Your devotion to each color and each combination of colors is increased by one" (`PlayRule::DevotionIncreased`; Altar of the
/// Pantheon). Read from its text, whatever has become of its abilities (CR 700.5a; the Altar's ruling of 2020-01-24: "If Altar of the
/// Pantheon loses its abilities, you'll still get a bonus to your devotion").
fn increase(cards: &CardTable, state: &GameState, id: ObjectId, card: CardId) -> u32 {
    if !cards.any_play_rules {
        return 0;
    }
    let rules = cards.texts_of(state, state.obj(id), card).flat_map(|text| cards.get(text).play_rules);
    rules.map(|rule| if let PlayRule::DevotionIncreased(n) = rule { u32::from(*n) } else { 0 }).sum()
}

/// "Your devotion to [color 1] and [color 2]" (CR 700.5): the mana symbols that are any of `colors` among the mana costs of
/// permanents `player` controls, counted now, and what an effect increases it by (`increase`), once however many colors; a hybrid symbol
/// of two of them ({W/B}) is one symbol and counts once. March of the Canonized prints it, and `devotion` is it for one color.
pub fn devotion_to_colors(q: &dyn Query, player: PlayerId, colors: ColorSet) -> u32 {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| counted(q.state(), id))
        .map(|id| q.mana_cost(id).symbols_among(colors) + increase(q.card_table(), q.state(), id, q.chars(id).card))
        .sum()
}

/// "Your devotion to [color]" or "to [color 1] and [color 2]" (CR 700.5) read by a static ability while the layers are applied:
/// the mana symbols that are any of `colors` among the mana costs of the permanents `player` controls, a symbol of two of
/// them once. It is worked out after copy, control and text-changing effects and before any other (CR 700.5a, an
/// exception to 613.10): each permanent's mana cost is its copiable values' (layer 1; none for a face-down one, CR 708.2a,
/// and a Room's unlocked doors, CR 709.5), and its controller is the one layer 2 settled (`LayerQuery::controller`). No
/// effect of a later layer changes a mana cost, so nothing of those layers changes the count, and a color-changing effect
/// on a permanent changes nothing either: devotion counts the symbols in its cost, not its colors.
pub fn devotion_in_layers(q: &dyn LayerQuery, player: PlayerId, colors: ColorSet) -> u32 {
    let state = q.state();
    state
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == player && counted(state, id))
        .map(|&id| {
            let chars = q.chars(id);
            mana_cost_of(&|card| q.cards().get(card), state.obj(id), &chars).symbols_among(colors) + increase(q.cards(), state, id, chars.card)
        })
        .sum()
}

/// The colors a text that names `COLORS`, a bit set of `Color`s, names with the words it has now (CR 612.2).
fn named<const COLORS: u8>(words: Words) -> ColorSet {
    ColorSet(COLORS).iter().fold(ColorSet::NONE, |set, color| set.with(words.color(color)))
}

/// "As long as your devotion to [`COLORS`] is less than `N`, [this] isn't a creature" (CR 700.5, 613.1d): the source alone,
/// while its controller's devotion to the colors - a bit set of `Color`s, `1 << Color::Red as u8`, two for a two-color God -
/// is below `N`, each color word read through the source's text (CR 612). It is asked whenever characteristics are worked
/// out (CR 611.3a), so the God is a creature the moment the count reaches `N` and stops being one the moment it drops.
fn devotion_below<const COLORS: u8, const N: u32>(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if source != affected {
        return false;
    }
    devotion_in_layers(q, q.controller(source), named::<COLORS>(q.words(source))) < N
}

/// "As long as your devotion to [`COLORS`] is less than `N`, [this] isn't a creature." (CR 700.5, 613.1d, layer 4): it
/// loses the creature type and its creature types, and has no power or toughness (`impending::not_a_creature`; CR 205.1a,
/// 208.3), staying a legendary enchantment; the ability works only on the battlefield, so the card is a creature card
/// everywhere else (the Gods' rulings). Purphoros, God of the Forge (red, five) prints it, as do the other Theros Gods -
/// Heliod, God of the Sun (white, five), Erebos, God of the Dead (black, five) and the rest - and the two-color ones
/// (Athreos, God of Passage: white and black, seven).
pub const fn not_a_creature_below<const COLORS: u8, const N: u32>(text: &'static str) -> StaticDef {
    static_ability(Layer::Type, devotion_below::<COLORS, N>, not_a_creature, text)
}

/// "This spell costs {X} less to cast, where X is your devotion to [`COLORS`]" (CR 601.2f, 118.7a, 700.5): X is counted as the
/// total cost is determined, from the permanents the caster controls (the spell itself is not one of them), each color word read
/// through the spell's text (CR 612). It takes off generic mana alone. `COLORS` is a bit set of `Color`s, `1 << Color::Black as u8` for
/// black. Marshmist Titan and Drag to the Underworld (black) and Daybreak Chimera (white) print it.
pub fn less_by_devotion_to<const COLORS: u8>(q: &dyn Query, spell: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(devotion_to_colors(q, player, named::<COLORS>(q.words(spell))))
}
