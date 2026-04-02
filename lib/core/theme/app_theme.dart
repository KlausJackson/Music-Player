import 'package:flutter/material.dart';
import 'app_colors.dart';

class AppTheme {
  static ThemeData get darkTheme => ThemeData(
        useMaterial3: true,
        brightness: Brightness.dark,
        colorScheme: const ColorScheme.dark(
          primary: AppColors.darkPrimary,
          secondary: AppColors.darkSecondary,
          tertiary: AppColors.darkAccent,
          surface: AppColors.darkSurface,
          onPrimary: Colors.white,
          onSecondary: Colors.black,
          onSurface: AppColors.darkText,
        ),
        scaffoldBackgroundColor: AppColors.darkBackground,
        cardColor: AppColors.darkCard,
        appBarTheme: const AppBarTheme(
          backgroundColor: AppColors.darkBackground,
          foregroundColor: AppColors.darkText,
          elevation: 0,
          centerTitle: true,
          titleTextStyle: TextStyle(
            fontSize: 18,
            fontWeight: FontWeight.w600,
            color: AppColors.darkText,
          ),
        ),
        bottomNavigationBarTheme: const BottomNavigationBarThemeData(
          backgroundColor: AppColors.darkSurface,
          selectedItemColor: AppColors.darkPrimary,
          unselectedItemColor: AppColors.darkTextSecondary,
          type: BottomNavigationBarType.fixed,
        ),
        textTheme: const TextTheme(
          displayLarge: TextStyle(
            fontSize: 32,
            fontWeight: FontWeight.w700,
            color: AppColors.darkText,
          ),
          headlineMedium: TextStyle(
            fontSize: 24,
            fontWeight: FontWeight.w600,
            color: AppColors.darkText,
          ),
          titleLarge: TextStyle(
            fontSize: 18,
            fontWeight: FontWeight.w600,
            color: AppColors.darkText,
          ),
          titleMedium: TextStyle(
            fontSize: 16,
            fontWeight: FontWeight.w500,
            color: AppColors.darkText,
          ),
          bodyLarge: TextStyle(
            fontSize: 14,
            color: AppColors.darkText,
          ),
          bodyMedium: TextStyle(
            fontSize: 12,
            color: AppColors.darkTextSecondary,
          ),
        ),
        sliderTheme: SliderThemeData(
          activeTrackColor: AppColors.darkPrimary,
          inactiveTrackColor: const Color.fromARGB(117, 107, 99, 255).withValues(alpha: 0.3),
          thumbColor: AppColors.darkPrimary,
          overlayColor: const Color.fromARGB(128, 107, 99, 255).withValues(alpha: 0.2),
        ),
        snackBarTheme: SnackBarThemeData(
          backgroundColor: AppColors.darkSurface,
          contentTextStyle: const TextStyle(color: AppColors.darkText),
          actionTextColor: AppColors.darkPrimary,
          behavior: SnackBarBehavior.floating,
        ),
        iconTheme: const IconThemeData(color: AppColors.darkText),
        dividerColor: AppColors.darkCard,
      );
}
