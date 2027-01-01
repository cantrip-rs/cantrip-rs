//! Protection (CR 702.16) printed on a permanent: "protection from [quality]". The core does what protection does - it
//! can't be the target of, enchanted or equipped by, blocked by, or dealt damage by what it is protected from (CR 702.16b-e,
//! `Chars::protected_from`); this is the static ability that gives the permanent its own protection, or gives it to a player
//! (`PlayerProtectionRule`), who can't be targeted, enchanted or dealt damage by the same.

use cantrip_api::*;

use crate::statics::{itself, subtype_word, you};

const FROM_COLORLESS: Question = Question::new("ProtectFromColorless", "protection from colorless?", "If you don't, you choose a color instead", "From colorless", "Choose a color");

/// "[It] gains protection from colorless or from the color of your choice until end of turn" (CR 702.16a, 611.2c, 608.2d): chosen as
/// the spell or ability resolves, a yes-or-no for colorless and on no a color, by its controller. Giver of Runes and Angelic
/// Intervention print it.
pub fn gain_from_colorless_or_chosen_color_until_end_of_turn(g: &mut dyn Game, item: &StackItem, permanent: ObjectId) -> Result<(), Suspend> {
    let colorless = g.ask(item.controller, RequestKind::May { source: item.object, purpose: Purpose::Ask(&FROM_COLORLESS) })?;
    let kind = if colorless == Answer::Yes {
        EffectKind::ProtectionFromColorCounts(ColorCounts::COLORLESS)
    } else {
        EffectKind::Protection(ColorSet::of(crate::choose_color(g, item.controller, item.object)?))
    };
    g.add_effect(item.object, permanent, kind, Duration::EndOfTurn);
    Ok(())
}

/// "You have protection from each of your opponents" (CR 702.16i, 702.16k) as a `CardDef::player_protection` entry: the
/// permanent's controller has a protection from each player who is their opponent, as control and the opponents are now, while
/// it is on the battlefield with its abilities. A keyword ability, so shared from its first card: Absolute Virtue prints it.
pub const YOU_HAVE_PROTECTION_FROM_EACH_OPPONENT: PlayerProtectionRule = PlayerProtectionRule { applies: you, apply: from_each_opponent_apply };

/// "Protection from each of your opponents" (CR 702.16i, 702.16k): "you" is the source's controller.
fn from_each_opponent_apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    for opponent in state.opponents(state.obj(source).controller) {
        chars.protection_players |= 1 << opponent.0;
    }
}

/// "Protection from everything" (CR 702.16j, layer 6) as a static ability's `StaticDef::apply`: it can't be blocked, enchanted,
/// equipped or targeted, and damage to it is prevented; the core does each of those. Progenitus, Hexdrinker and Vexilus Praetor
/// print it.
pub fn from_everything_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_everything = true;
}

/// Whether a static ability's `text` is the keyword itself: "Protection from Demons", and "Void Shields — Protection from mana value
/// 3 or less" (Reaver Titan), whose flavor word means nothing (CR 207.2d). "This creature has protection from ..." is an ability that
/// gives it, which a card off the battlefield doesn't have.
fn is_printed_protection(text: &str) -> bool {
    text.rsplit(" — ").next().is_some_and(|ability| ability.starts_with("Protection from"))
}

/// "This has protection as long as [a card in exile] has protection": every protection `card` has, whatever it is from (CR 702.16a),
/// added to `chars` in layer 6. Protection from anything but colors is printed as a static ability, which no layer applies to a card
/// that is not on the battlefield, so the printed ones are applied here. A new kind of protection in `Chars` is added here, once.
/// Death-Mask Duplicant prints it, and `gain_its_keywords` has it among others.
pub fn gain_every_protection_of(view: &dyn LayerQuery, card: ObjectId, chars: &mut Chars) {
    let mut theirs = view.chars(card);
    for printed in view.cards().get(view.text_of(card)).statics.iter().filter(|s| is_printed_protection(s.text)) {
        (printed.apply)(view, card, &mut theirs);
    }
    chars.protection = ColorSet(chars.protection.0 | theirs.protection_colors().0);
    chars.protection_types = TypeSet(chars.protection_types.0 | theirs.protection_card_types().0);
    let rare = theirs.rare_protections();
    chars.protect_rarely(|own| {
        own.subtypes = own.subtypes.union(rare.subtypes);
        own.creatures_without = own.creatures_without.union(rare.creatures_without);
        own.creatures_of = own.creatures_of.union(rare.creatures_of);
        own.mana_values = own.mana_values.union(rare.mana_values);
    });
    chars.protection_players |= theirs.protection_players;
    chars.protection_color_counts = chars.protection_color_counts.union(theirs.protection_color_counts);
    chars.protection_colored_spells |= theirs.protection_colored_spells;
    chars.protection_spell_types = TypeSet(chars.protection_spell_types.0 | theirs.protection_spell_types.0);
    chars.protection_snow |= theirs.protection_snow;
    chars.protection_corrupted |= theirs.protection_corrupted;
    chars.protection_ring_bearers |= theirs.protection_ring_bearers;
    chars.protection_spells |= theirs.protection_spells;
    chars.protection_cast_this_turn |= theirs.protection_cast_this_turn;
    chars.protection_everything |= theirs.protection_everything;
}

/// "This has flying as long as [a card in exile] has flying. The same is true for first strike, double strike, deathtouch, haste,
/// hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance" (CR 613.1f): each of these `card` has, as it
/// is in exile, added to `chars` in layer 6 - each with its variants (`keywords_they_have`), protection with whatever it is from (CR
/// 702.16a). Wretched Bonemass (Altar of the Wretched) and Rayami, First of the Fallen print it.
pub fn gain_its_keywords(view: &dyn LayerQuery, card: ObjectId, chars: &mut Chars) {
    const SHARED: Keywords = Keywords::of(&[
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::DoubleStrike,
        Keyword::Deathtouch,
        Keyword::Haste,
        Keyword::Hexproof,
        Keyword::Indestructible,
        Keyword::Lifelink,
        Keyword::Menace,
        Keyword::Reach,
        Keyword::Trample,
        Keyword::Vigilance,
    ]);
    crate::keywords_they_have::has_those_of(&view.chars(card), SHARED, chars);
    gain_every_protection_of(view, card, chars);
}

/// "You have protection from the chosen card type" (CR 702.16a, 607.2d) as a `CardDef::player_protection` entry: the
/// permanent's controller, from sources of the type chosen as it entered, while it is on the battlefield with its abilities.
/// Serra's Emissary prints it ("You and creatures you control have ..."), its creatures' half `from_chosen_card_type_apply`.
pub const YOU_HAVE_PROTECTION_FROM_THE_CHOSEN_CARD_TYPE: PlayerProtectionRule = PlayerProtectionRule { applies: you, apply: from_chosen_card_type_apply };

/// "Protection from the chosen card type" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`: the card type
/// chosen as the source entered (CR 607.2d, `choose::chosen_card_type_in_layers`). Nothing while none is chosen, or while the
/// one chosen is one of the five no object here has (a scheme): there is no source of it. A dungeon is a
/// source, of its room abilities (CR 309.4c), so it is none of the five.
pub fn from_chosen_card_type_apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = crate::choose::chosen_card_type_in_layers(view, source) {
        chars.protection_types = chars.protection_types.with(chosen);
    }
}

/// "You have protection from the chosen card name" (CR 702.16a, 607.2d) as a `CardDef::player_protection` entry: the
/// permanent's controller, from everything with the name chosen as it entered (CR 201.2a), while it is on the battlefield with
/// its abilities. Runed Halo prints it.
pub const YOU_HAVE_PROTECTION_FROM_THE_CHOSEN_CARD_NAME: PlayerProtectionRule = PlayerProtectionRule { applies: you, apply: from_chosen_card_name_apply };

/// "Protection from the chosen card name": the name the source's text chose as it entered (CR 607.2d), nothing while none is.
fn from_chosen_card_name_apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(card) = view.state().chosen_card(view.linked_to(source)) {
        chars.protection_name = Some(view.cards().get(card).name);
    }
}

/// "Protection from [color]" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`, `COLOR` a `Color` as `u8`. The
/// color is a word of the permanent's own text (CR 612.2): a text-changing effect changes what it is protected from.
pub fn from_color<const COLOR: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.protection = chars.protection.with(view.words(source).color(Color::ALL[COLOR as usize]));
}

/// The permanent's own "protection from [color]" (CR 702.16a): Kor Firewalker's "protection from red".
pub const fn from<const COLOR: u8>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_color::<COLOR>, text)
}

/// "Protection from [card type]" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`, `TYPE` a `CardType` as `u8`:
/// it can't be the target of, enchanted or equipped by, blocked by, or dealt damage by a source of that type (CR 702.16b-e, `Chars::protection_types`). Hexdrinker's level
/// ability applies it under a condition of its own; Emrakul, the Promised End prints it outright (`from_type`).
pub fn from_type_apply<const TYPE: u8>(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    if let Some(&t) = CardType::ALL.iter().find(|&&t| t as u8 == TYPE) {
        chars.protection_types = chars.protection_types.with(t);
    }
}

/// The permanent's own "protection from [card type]" (CR 702.16a): Emrakul, the Promised End's "protection from instants".
pub const fn from_type<const TYPE: u8>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_type_apply::<TYPE>, text)
}

/// "Protection from [creature type]" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`, `SUBTYPE` a `Subtype` as
/// `u16` (`lands::sub`): it can't be the target of, enchanted or equipped by, blocked by, or dealt damage by a source that is
/// that type (CR 702.16b-e, `RareProtections::subtypes`). The type is a word of the permanent's own text (CR 612.2). Baneslayer
/// Angel (Demons, Dragons), Dragonstalker (Dragons) and Grave Bramble (Zombies) print it.
pub fn from_subtype_apply<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(word) = subtype_word(view, source, SUBTYPE) {
        chars.protect_rarely(|rare| rare.subtypes = rare.subtypes.with(word));
    }
}

/// The permanent's own "protection from [creature type]" (CR 702.16a): Baneslayer Angel's "protection from Demons".
pub const fn from_subtype<const SUBTYPE: u16>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_subtype_apply::<SUBTYPE>, text)
}

/// "Protection from non-[creature type] creatures" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`, `SUBTYPE` a
/// `Subtype` as `u16`: it can't be the target of, enchanted or equipped by, blocked by, or dealt damage by a creature that is not
/// that type (CR 702.16b-e, `RareProtections::creatures_without`). A source that is no creature is not covered, whatever its
/// types. The type is a word of the permanent's own text (CR 612.2). Harbinger of Spring prints it.
pub fn from_creatures_without_apply<const SUBTYPE: u16>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(word) = subtype_word(view, source, SUBTYPE) {
        chars.protect_rarely(|rare| rare.creatures_without = rare.creatures_without.with(word));
    }
}

/// The permanent's own "protection from non-[creature type] creatures" (CR 702.16a): Harbinger of Spring's "protection from
/// non-Spirit creatures".
pub const fn from_creatures_without<const SUBTYPE: u16>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_creatures_without_apply::<SUBTYPE>, text)
}

/// "Protection from each color" (CR 702.16h, layer 6) as a static ability's `StaticDef::apply`: protection from white, blue,
/// black, red and green at once. The phrase prints no color word, so a text-changing effect changes none of the five (CR 612.2).
/// It is protection from the colors and not from colorless (CR 105.2c). Iridescent Angel prints it.
pub fn from_each_color_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection = Color::ALL.into_iter().fold(chars.protection, ColorSet::with);
}

/// The permanent's own "protection from each color" (CR 702.16h): Iridescent Angel's.
pub const fn from_each_color(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_each_color_apply, text)
}

/// "Protection from multicolored" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`: it can't be the target of,
/// enchanted or equipped by, blocked by, or dealt damage by a source that is two or more colors (CR 105.2b, 702.16b-e,
/// `Chars::protection_color_counts`). The phrase prints no color word (CR 612.2).
pub fn from_multicolored_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_color_counts = chars.protection_color_counts.union(ColorCounts::MULTICOLORED);
}

/// The permanent's own "protection from multicolored" (CR 702.16a): Soldier of the Pantheon and Spectrum Sentinel print it.
pub const fn from_multicolored(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_multicolored_apply, text)
}

/// "Protection from monocolored" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`: from every source that is exactly
/// one color (CR 105.2a), whichever, as `from_multicolored_apply` is from those of two or more.
pub fn from_monocolored_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_color_counts = chars.protection_color_counts.union(ColorCounts::MONOCOLORED);
}

/// The permanent's own "protection from monocolored" (CR 702.16a): Guardian of the Guildpact prints it.
pub const fn from_monocolored(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_monocolored_apply, text)
}

/// "Protection from mana value N or greater" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`: it can't be the
/// target of, enchanted or equipped by, blocked by, or dealt damage by a source whose mana value (CR 202.3) is `LEAST` or more
/// (CR 702.16b-e, `RareProtections::mana_values`). Mistmeadow Skulk prints it.
pub fn from_mana_value_at_least_apply<const LEAST: u32>(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protect_from_mana_values(ManaValueSet::at_least(LEAST));
}

/// The permanent's own "protection from mana value N or greater" (CR 702.16a): Mistmeadow Skulk's "protection from mana value
/// 3 or greater".
pub const fn from_mana_value_at_least<const LEAST: u32>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_mana_value_at_least_apply::<LEAST>, text)
}

/// "Protection from snow" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`: from every source with the snow
/// supertype (CR 205.4a, `Chars::protection_snow`), which is no color or type word of the text (CR 612.2).
pub fn from_snow_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_snow = true;
}

/// The permanent's own "protection from snow" (CR 702.16a): Ronom Hulk prints it.
pub const fn from_snow(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_snow_apply, text)
}

/// "Protection from permanents with corruption counters on them" (CR 702.16a, layer 6) as a static ability's `StaticDef::apply`:
/// from every source that is a permanent with one, or was as it last was on the battlefield (`Chars::corrupted`).
pub fn from_permanents_with_corruption_counters_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_corrupted = true;
}

/// The permanent's own "protection from permanents with corruption counters on them" (CR 702.16a): Geyadrone Dihada prints it.
pub const fn from_permanents_with_corruption_counters(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_permanents_with_corruption_counters_apply, text)
}

/// "Protection from Ring-bearers" (CR 702.16a, 701.54b, layer 6) as a static ability's `StaticDef::apply`: from every source that is
/// any player's Ring-bearer, or was one as it last was on the battlefield (`Chars::ring_bearer`). Lord of the Nazgûl prints it.
pub fn from_ring_bearers_apply(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection_ring_bearers = true;
}

/// "Enchanted creature has protection from [color]. This effect doesn't remove this Aura." (CR 702.16n, layer 6) as a static
/// ability's `StaticDef::apply`, `COLOR` a `Color` as `u8`: protection in every way (CR 702.16b-e), but the Aura giving it is
/// not put into its owner's graveyard by it (`Chars::protect_sparing`). The color is a word of the Aura's text (CR 612.2).
pub fn from_color_not_removing_this_aura_apply<const COLOR: u8>(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let color = view.words(source).color(Color::ALL[COLOR as usize]);
    chars.protect_sparing(ColorSet::of(color), TypeSet::NONE, Spares::Aura(source));
}

/// An Aura's "Enchanted creature has protection from [color]. This effect doesn't remove this Aura." (CR 702.16n): Black Ward,
/// Blue Ward, Green Ward, Red Ward and White Ward print it.
pub const fn enchanted_from_color_not_removing_this_aura<const COLOR: u8>(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, crate::attach::attached_object, from_color_not_removing_this_aura_apply::<COLOR>, text)
}

/// "Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura." (CR 702.16n, layer 6) as a
/// static ability's `StaticDef::apply`: the color chosen as the Aura entered (CR 607.2d), no color word, so a text-changing effect
/// leaves it (CR 612.2). An Aura with none chosen gives nothing.
pub fn from_chosen_color_not_removing_this_aura_apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = view.state().chosen_color(view.linked_to(source)) {
        chars.protect_sparing(ColorSet::of(color), TypeSet::NONE, Spares::Aura(source));
    }
}

/// An Aura's "Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura." (CR 702.16n), its
/// color chosen as it enters (`mana::aura_enters_choosing_a_color`): Cho-Manno's Blessing, Flickering Ward, Floating Shield,
/// Pentarch Ward and Ward of Lights print it.
pub const fn enchanted_from_chosen_color_not_removing_this_aura(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, crate::attach::attached_object, from_chosen_color_not_removing_this_aura_apply, text)
}

/// "Protection from the chosen color" (CR 702.16a, 607.2d, layer 6) as a static ability's `StaticDef::apply`: the color chosen as
/// the permanent entered, nothing while none is chosen. No color word is printed, so a text-changing effect leaves it (CR 612.2).
/// Order of the Stars and Voice of All print it of themselves, Ward Sliver of all Slivers.
pub fn from_chosen_color_apply(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = view.state().chosen_color(view.linked_to(source)) {
        chars.protection = chars.protection.with(color);
    }
}

/// The permanent's own "protection from the chosen color" (CR 702.16a): Order of the Stars' and Voice of All's.
pub const fn from_chosen_color(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, itself, from_chosen_color_apply, text)
}

/// "Enchanted creature has protection from creatures" (CR 702.16a, layer 6): `from_type_apply` for creatures, given to the creature
/// the Aura enchants. Holy Mantle, Spirit Mantle and Unquestioned Authority print it.
pub const fn enchanted_from_creatures(text: &'static str) -> StaticDef {
    static_ability(Layer::Ability, crate::attach::attached_object, from_type_apply::<{ CardType::Creature as u8 }>, text)
}
