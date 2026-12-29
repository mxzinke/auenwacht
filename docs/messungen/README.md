# Welche Messungen die Technik erklären

Die Werte stammen aus einzelnen Vergleichen im Dezember 2026. Sie gelten für die jeweilige Szene und Hardware. Sie sagen keine Bildrate für die nächste Fassung voraus.

**Wahl der Engine auf dem M2 Air.** Im Dorf brauchte Godot 4.8 für 99 von 100 Bildern höchstens 31 ms, Bevy 0.20 bis zu 84 ms. Abends an der Burg lag Bevy vorn.<br>
Das Spiel nutzt Godot. Nacht und Lampen brauchen einen eigenen Vergleich.

**Auflösung auf dem M2 Air.** Mit kleinerem Bild, zweifacher Kantenglättung und räumlicher Vergrößerung sank die Bildzeit am Wasser von 29,9 auf 19,5 ms. Die zeitliche Variante verschluckte Niederschlag.<br>
Die räumliche Vergrößerung lässt Regen und Schnee sichtbar. Schrift und Tafeln bleiben in voller Größe.

**Fugenschatten auf der Intel P530.** Der Verzicht auf den Normalenvorlauf sparte 15 bis 18 ms. Der eigene Schatten aus der Tiefe kostete rund 6 ms.<br>
Die Shader nutzen die gemeinsame Tiefenkarte. Ein zusätzlicher Abruf der Normalen würde den Vorlauf wieder nötig machen.

**Wiese aus 50 Metern Entfernung.** In der Sommeransicht des großen Dorfs sank die Zahl der Zeichenaufrufe für das Kraut von 239 auf 75. Die Zahl der berechneten Ecken stieg.<br>
Gräser und Blumen teilen sich ein Netz. Die dichten Halme behalten kleinere Kacheln für den Wechsel der Detailstufe.

**Zeichnen auf einem eigenen Thread unter Linux.** Bei ausgelasteter P530 blieb die Bildrate fast gleich. Vom Klick bis zum fertigen Bild stieg der Median von 84 auf 105 ms.<br>
Bei dieser Einstellung zählen auch die Antwortzeiten. Die Rechenzeit des Hauptthreads allein reicht für den Vergleich nicht aus.

**Laden auf der P530.** Mit warmem Shadercache sank die mittlere Rechenzeit des Hauptthreads beim erneuten Laden des großen Dorfes von 2,7 auf 2,1 Sekunden.<br>
Figuren, Häuser und Wiese lassen sich nebenläufig vorbereiten. Für einen Vergleich gehören Kaltstart und erneutes Laden in getrennte Läufe.

**Shader beim ersten Start unter Linux.** Mit vorbereiteten Materialien übersetzte das Spiel noch 4 statt rund 75 Shader selbst.<br>
Beim Packen braucht jeder Shader ein gespeichertes Material. Die Vorbereitung muss zur Plattform und zur verwendeten Godot-Fassung passen.

**Eigenes Godot unter Vulkan.** Pro Bild entfielen rechnerisch 409 bis 682 MB Speicherverkehr. In 27 angehaltenen Ansichten blieben die Unterschiede im Bereich des üblichen Flimmerns.<br>
Die [zusammengelegten Durchgänge](../../spiel/eigenes-godot/LIESMICH.md) lassen sich so auf Bildfehler prüfen. Den Zeitgewinn auf Metal muss man gesondert messen.

**Plätze im Dorf.** Im Lauf mit Saat 1 lagen bei rund 9,6 Millionen geprüften Paarsekunden im Freien 11 Abstände unter 35 cm. Kampf, Gespräche und Paare an der Hand waren ausgenommen.<br>
Die Regeln reservieren das Ziel schon im Arbeitsplan. Bei Änderungen an den Modellen sind Standpunkt und Ablage gemeinsam zu prüfen.

**Leute und Kampf auf der P530.** Im Dorf mit 227 Leuten sank die mittlere Zeit des Hauptthreads von 20,5 auf 18,1 ms, im Kampf von 27,3 auf 24,0 ms. Feine Messpunkte je Person verfälschten die Summe.<br>
Für den Vergleich genügt das normale Profil. Nur für die Suche innerhalb eines Arbeitsschritts lohnt sich das Detailprofil mit einem Plus am Namen.
