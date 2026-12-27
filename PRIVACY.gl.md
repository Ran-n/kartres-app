<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:31:33.378822
+ Revised: 	2026/12/27 11:53:35.325448
-->

# Que garda Kartres de ti

En vigor dende o 24 de decembro de 2026, para a aplicación Kartres en Android, Windows e a web, e o seu servidor de
contas. Tamén en [inglés](PRIVACY.md).

Kartres non ten anuncios, nin estatísticas de uso, nin rastrexo, e non lle vende nin lle dá os teus datos a ninguén.

## Na túa conta, no servidor

- O teu nome de usuario, e unha pegada do contrasinal e do código de recuperación. Ningún dos dous se pode volver ler.
- Os nomes dos aparellos con sesión aberta, como «Kartres on Android», e cando se usou cada un por última vez.
- O que adestras e apuntas: as respostas sobre o teu obxectivo, a túa experiencia e onde che doe, os plans, as series e
  como as sentiches, e o peso corporal e o cardio se os apuntas. Parte disto fala da túa saúde. Só se garda para
  devolvercho nos teus aparellos.
- Os axustes, como o tema e a mascota.
- Se te subscribes: se tes a subscrición, ata cando, e o número de cliente que che dá Stripe. Págase na páxina de Stripe,
  así que nin a túa tarxeta nin o teu nome chegan a Kartres. A [política de Stripe](https://stripe.com/privacy) di o que
  garda ela.

Non se piden nin correo, nin nome, nin idade, nin lugar. Para que ninguén adiviñe contrasinais, o servidor conta os
intentos errados por nome de usuario e por enderezo de rede durante 15 minutos, e as contas novas por enderezo de rede
durante un día, só na memoria. O seu rexistro de fallos chámalles ás contas por un número, nunca polo nome de usuario, e
non leva nada do que escribiches.

O servidor lévao o desenvolvedor, na Unión Europea. O tráfico pasa por Cloudflare, que o leva cifrado dende o teu
aparello e cifrado ata o servidor, pero ábreo no camiño para pasalo: ve o teu enderezo de rede e podería ver o resto.

## No teu aparello

O mesmo adestramento e axustes, para que a aplicación funcione sen conexión, e a chave que mantén a sesión aberta. Ao
pechar a sesión bórranse o adestramento e a chave. Os axustes, como a lingua e o tema, quedan no aparello ata que quites
a aplicación ou borres os seus datos.

A aplicación web vén de GitHub Pages, así que GitHub ve o enderezo de rede de quen a abre.

## Que podes facer

En Axustes › Conta:

- **Descargar os meus datos** dáche todo o que ten o servidor, nun ficheiro.
- **Borrar a conta** borra no momento todo o do servidor, e o adestramento do aparello, e remata a subscrición de pago. As copias de
  seguridade de cada noite, que só pode ler o propio servizo, consérvano 14 días máis como moito.

Sen conta, nada do que escribes sae do teu aparello. A aplicación si lle pregunta ao servidor de contas cada medio minuto
se está accesible, e así el e Cloudflare ven o teu enderezo de rede.

## Actualizacións

Cada vez que arrancan, e cada hora mentres están abertas, as aplicacións de Windows e Android pregúntanlles a GitHub e a
GitLab cal é a última versión, e só baixan unha nova cando ti o dis. Volven preguntar aos 15 minutos se unha comprobación
falla ou se a versión nova aínda non ten ficheiro para o teu sistema; e se outro aparello teu ten un Kartres máis novo,
preguntan no momento e, se falla, aos poucos minutos. Coma en calquera visita, eles ven o teu enderezo de rede; de ti non
se manda nada. En Axustes › Actualizacións podes apagar estas comprobacións, agás en dous casos nos que o aviso é o único
xeito de actualizar: ata que entres na conta e teñas un plan, e cando outro aparello teu ten un Kartres máis novo. Unha
copia que compilases ti non pregunta nunca, e a aplicación web tampouco.

## Dúbidas

Escribe a [ran.hash@proton.me](mailto:ran.hash@proton.me). Se cres que se tratan mal os teus datos, tamén podes
reclamar ante a autoridade de protección de datos do teu país (en España, a [AEPD](https://www.aepd.es)).
